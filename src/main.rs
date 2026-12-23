#![windows_subsystem = "windows"]
//! NelonDeck: lê os dados do PC e atende o celular em 127.0.0.1 (só este PC e o cabo USB).
mod bandeja;
mod celular;
mod chat;
mod config;
mod jogos;
mod log;
mod obs;
mod pc;
mod placa;
mod som;

use obs::Pedido;
use serde_json::{json, Value};
use std::{
    io::Read,
    sync::{mpsc, Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use tiny_http::{Header, Method, Request, Response, Server};
use windows::{
    core::HSTRING,
    Win32::{System::SystemInformation::GetLocalTime, UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL}},
};

pub const PORTA: u16 = 8787;
type Dado = Arc<Mutex<Value>>;

/// Mede tudo uma vez por segundo.
fn medir(saida: Dado) {
    let placa = placa::Placa::abrir();
    log::anotar(if placa.is_some() { "Placa AMD encontrada" } else { "Sem dados de placa AMD" });
    let clock = pc::Clock::abrir();
    let (mut cpu, mut rede, mut quando) = (pc::cpu(), pc::rede(), Instant::now());
    loop {
        thread::sleep(Duration::from_secs(1));
        let (c, r, seg) = (pc::cpu(), pc::rede(), quando.elapsed().as_secs_f64());
        let total = c.1.saturating_sub(cpu.1).max(1) as f64;
        let uso = 100.0 * (1.0 - c.0.saturating_sub(cpu.0) as f64 / total);
        // A maior de todas: somar contaria duas vezes as placas virtuais.
        let (mut baixa, mut sobe) = (0, 0);
        for n in &r {
            if let Some(v) = rede.iter().find(|v| v.0 == n.0) {
                baixa = baixa.max(n.1.saturating_sub(v.1));
                sobe = sobe.max(n.2.saturating_sub(v.2));
            }
        }
        (cpu, rede, quando) = (c, r, Instant::now());
        let ram = pc::memoria();
        let mut dados = json!({
            "cpu": uso.clamp(0.0, 100.0).round() as i32,
            "ram": ram.0, "ram_total": ram.1,
            "cpu_mhz": clock.as_ref().and_then(|c| c.mhz()),
            "baixa": baixa as f64 * 8.0 / seg, "sobe": sobe as f64 * 8.0 / seg, "disco": pc::disco_livre(),
        });
        for (nome, v) in placa.as_ref().and_then(|p| p.ler()).unwrap_or_default() {
            dados[nome] = json!(v);
        }
        *saida.lock().unwrap() = dados;
    }
}

fn abrir(atalho: &Value) -> bool {
    let mut alvo = atalho["abrir"].as_str().unwrap_or("").to_string();
    if alvo.is_empty() {
        return false;
    }
    for v in ["LOCALAPPDATA", "APPDATA", "PROGRAMFILES"] {
        alvo = alvo.replace(&format!("%{v}%"), &std::env::var(v).unwrap_or_default());
    }
    if !alvo.contains("://") {
        alvo = alvo.replace('/', "\\");
    }
    let pasta = if alvo.contains("://") { String::new() } else { alvo.rsplit_once('\\').map(|p| p.0.to_string()).unwrap_or_default() };
    let r = unsafe {
        ShellExecuteW(None, &HSTRING::from("open"), &HSTRING::from(alvo),
            &HSTRING::from(atalho["opcoes"].as_str().unwrap_or("")), &HSTRING::from(pasta), SW_SHOWNORMAL)
    };
    r.0 as isize > 32
}

fn cabecalho(r: &Request, nome: &'static str) -> String {
    r.headers().iter().find(|h| h.field.equiv(nome)).map(|h| h.value.as_str().to_string()).unwrap_or_default()
}

fn agir(corpo: &Value, conf: &mut Value, fila: &mpsc::Sender<Pedido>, cel: &celular::Situacao, bate: &chat::Dado) -> bool {
    let v = &corpo["v"];
    match corpo["tipo"].as_str().unwrap_or("") {
        "abrir" => v.as_u64().and_then(|i| conf["atalhos"].get(i as usize)).map(abrir).unwrap_or(false),
        "mic" => v.as_bool().map(|b| som::mutar_mic(b).is_ok()).unwrap_or(false),
        "discord" => v.as_bool().map(|b| som::mutar_discord(b).is_ok()).unwrap_or(false),
        "volume" => v.as_i64().map(|n| som::mudar_volume(n as i32).is_ok()).unwrap_or(false),
        "cena" => v.as_str().map(|n| fila.send(Pedido::Cena(n.into())).is_ok()).unwrap_or(false),
        "live" => v.as_bool().map(|b| fila.send(Pedido::Live(b)).is_ok()).unwrap_or(false),
        "twitch" => {
            let Some(c) = v.as_str().and_then(chat::canal_valido) else { return false };
            chat::trocar(bate, &c);
            conf["twitch"] = c.into();
            config::gravar(conf)
        }
        "inicio" => v.as_bool().map(bandeja::mudar_inicio).unwrap_or(false),
        "preparar" => celular::preparar(cel.clone()),
        "abrir_tema" => abrir(&jogos::do_tema(conf["tema"].as_str().unwrap_or("tatico"))),
        "abrir_obs" => jogos::fixos().iter().find(|a| a["nome"] == "OBS").map(abrir).unwrap_or(false),
        "tema" => match v.as_str() {
            Some(t @ ("tatico" | "sobrevivencia" | "jurassico")) => { conf["tema"] = t.into(); config::gravar(conf) }
            _ => false,
        },
        // O celular só manda o número do lugar e o id; o que abrir vem da lista feita aqui no PC.
        "trocar" => {
            let Some(novo) = jogos::todos().into_iter().find(|j| j["id"] == v["id"]) else { return false };
            let i = v["lugar"].as_u64().unwrap_or(99) as usize;
            let Some(l) = conf["atalhos"].as_array_mut().filter(|l| i < l.len()) else { return false };
            // Se já estava em outro lugar, os dois trocam de posição.
            if let Some(j) = l.iter().position(|a| jogos::id(a) == jogos::id(&novo)) { l.swap(i, j); } else { l[i] = novo; }
            config::gravar(conf)
        }
        _ => false,
    }
}

/// Arte de cada tema: 0 atalhos, 1 monitor, 2 live.
fn fundo(nome: &str) -> Option<&'static [u8]> {
    Some(match nome {
        "tatico-0.jpg" => include_bytes!("../tela/tatico-0.jpg"),
        "tatico-1.jpg" => include_bytes!("../tela/tatico-1.jpg"),
        "tatico-2.jpg" => include_bytes!("../tela/tatico-2.jpg"),
        "sobrevivencia-0.jpg" => include_bytes!("../tela/sobrevivencia-0.jpg"),
        "sobrevivencia-1.jpg" => include_bytes!("../tela/sobrevivencia-1.jpg"),
        "sobrevivencia-2.jpg" => include_bytes!("../tela/sobrevivencia-2.jpg"),
        "jurassico-0.jpg" => include_bytes!("../tela/jurassico-0.jpg"),
        "jurassico-1.jpg" => include_bytes!("../tela/jurassico-1.jpg"),
        "jurassico-2.jpg" => include_bytes!("../tela/jurassico-2.jpg"),
        _ => return None,
    })
}

fn atender(srv: Server, mut conf: Value, medidas: Dado, live: Dado, fila: mpsc::Sender<Pedido>, cel: celular::Situacao, bate: chat::Dado) {
    som::iniciar();
    for mut req in srv.incoming_requests() {
        let host = cabecalho(&req, "Host");
        // Impede que um site aberto no navegador do PC use o painel.
        let nosso = host == format!("127.0.0.1:{PORTA}") || host == format!("localhost:{PORTA}");
        let caminho = req.url().split('?').next().unwrap_or("").to_string();
        let (codigo, tipo, dados): (u16, &str, Vec<u8>) = match (nosso, req.method(), caminho.as_str()) {
            (false, ..) => (403, "text/plain", vec![]),
            (_, Method::Get, "/") => (200, "text/html; charset=utf-8", include_bytes!("../tela/index.html").to_vec()),
            (_, Method::Get, "/ajuda") => (200, "text/html; charset=utf-8", include_bytes!("../tela/ajuda.html").to_vec()),
            (_, Method::Get, "/textos.js") => (200, "text/javascript; charset=utf-8", include_bytes!("../tela/textos.js").to_vec()),
            (_, Method::Get, "/icone.png") => (200, "image/png", include_bytes!("../icone.png").to_vec()),
            (_, Method::Get, "/chat") => {
                let desde = req.url().split("desde=").nth(1).and_then(|n| n.parse().ok()).unwrap_or(0);
                (200, "application/json", chat::ler(&bate, desde).to_string().into_bytes())
            }
            (_, Method::Get, "/celular") => {
                let mut c = cel.lock().unwrap().clone();
                c["inicio"] = bandeja::inicia_junto().into();
                (200, "application/json", c.to_string().into_bytes())
            }
            (_, Method::Get, "/barlow.woff2") => (200, "font/woff2", include_bytes!("../tela/barlow.woff2").to_vec()),
            (_, Method::Get, "/teko.woff2") => (200, "font/woff2", include_bytes!("../tela/teko.woff2").to_vec()),
            (_, Method::Get, "/stardos.woff2") => (200, "font/woff2", include_bytes!("../tela/stardos.woff2").to_vec()),
            (_, Method::Get, "/caesar.woff2") => (200, "font/woff2", include_bytes!("../tela/caesar.woff2").to_vec()),
            (_, Method::Get, "/estado") => {
                let mut e = medidas.lock().unwrap().clone();
                let h = unsafe { GetLocalTime() };
                e["hora"] = format!("{:02}:{:02}", h.wHour, h.wMinute).into();
                e["mic"] = json!(som::mic_mudo().ok());
                e["discord"] = json!(som::discord_mudo());
                e["volume"] = json!(som::volume().ok());
                e["obs"] = live.lock().unwrap().clone();
                e["atalhos"] = conf["atalhos"].as_array().into_iter().flatten().map(|a| json!({ "nome": a["nome"], "id": jogos::id(a) })).collect();
                e["tema"] = conf["tema"].clone();
                e["versao"] = env!("CARGO_PKG_VERSION").into();
                (200, "application/json", e.to_string().into_bytes())
            }
            (_, Method::Get, "/opcoes") => {
                let l: Vec<_> = jogos::todos().iter().map(|j| json!({ "id": j["id"], "nome": j["nome"] })).collect();
                (200, "application/json", json!(l).to_string().into_bytes())
            }
            (_, Method::Get, c) if c.starts_with("/fundo/") => match fundo(&c[7..]) {
                Some(d) => (200, "image/jpeg", d.to_vec()),
                None => (404, "text/plain", vec![]),
            },
            (_, Method::Post, "/acao") if cabecalho(&req, "X-Painel") == "1" => {
                let mut t = String::new();
                let _ = req.as_reader().take(4096).read_to_string(&mut t);
                let ok = agir(&serde_json::from_str(&t).unwrap_or(Value::Null), &mut conf, &fila, &cel, &bate);
                if !ok {
                    let tipo: String = serde_json::from_str::<Value>(&t).ok().and_then(|v| v["tipo"].as_str().map(|s| s.chars().filter(|c| c.is_ascii_lowercase() || *c == '_').take(20).collect())).unwrap_or_default();
                    log::anotar(&format!("Ação falhou: {tipo}"));
                }
                (if ok { 200 } else { 400 }, "application/json", json!({ "ok": ok }).to_string().into_bytes())
            }
            _ => (404, "text/plain", vec![]),
        };
        let cab = |n: &str, v: &str| Header::from_bytes(n, v).unwrap();
        let _ = req.respond(Response::from_data(dados).with_status_code(codigo)
            .with_header(cab("Content-Type", tipo)).with_header(cab("Cache-Control", if tipo == "image/jpeg" { "max-age=86400" } else { "no-store" })));
    }
}

fn main() {
    let (conf, primeira_vez) = match config::ler() {
        Ok(c) => c,
        Err(e) => return bandeja::aviso(&e),
    };
    let srv = match Server::http(("127.0.0.1", PORTA)) {
        Ok(s) => s,
        Err(_) => return bandeja::aviso(bandeja::tr("O NelonDeck já está aberto. Procure o ícone perto do relógio.", "NelonDeck is already open. Look for its icon near the clock.", "NelonDeck ya está abierto. Busca su icono junto al reloj.")),
    };
    log::iniciar();
    let medidas: Dado = Arc::new(Mutex::new(json!({})));
    let live: Dado = Arc::new(Mutex::new(json!({ "ligado": false })));
    let (envia, recebe) = mpsc::channel();

    let m = medidas.clone();
    thread::spawn(move || medir(m));
    let (l, senha) = (live.clone(), conf["obs_senha"].as_str().unwrap_or("").to_string());
    thread::spawn(move || obs::rodar(senha, recebe, l));
    let bate = chat::Dado::default();
    chat::trocar(&bate, &conf["twitch"].as_str().and_then(chat::canal_valido).unwrap_or_default());
    let b = bate.clone();
    thread::spawn(move || chat::rodar(b));
    let cel = celular::nova();
    let c = cel.clone();
    thread::spawn(move || celular::vigiar(c));
    thread::spawn(move || atender(srv, conf, medidas, live, envia, cel, bate));

    if primeira_vez {
        bandeja::abrir("ajuda");
    }
    bandeja::rodar();
}
