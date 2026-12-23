//! Chat da Twitch, só leitura: entra como visitante anônimo, sem login nem senha.
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    io::{BufRead, BufReader, ErrorKind, Write},
    net::{TcpStream, ToSocketAddrs},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct Chat {
    canal: String,
    ligado: bool,
    total: u64,
    msgs: VecDeque<Value>,
}
pub type Dado = Arc<Mutex<Chat>>;

/// Aceita o nome do canal ou o link dele. None = nome impossível na Twitch.
pub fn canal_valido(t: &str) -> Option<String> {
    let c = t.trim().trim_end_matches('/').rsplit('/').next().unwrap_or("").trim_start_matches('@').to_lowercase();
    (c.len() <= 25 && c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')).then_some(c)
}

pub fn trocar(d: &Dado, canal: &str) {
    *d.lock().unwrap() = Chat { canal: canal.into(), ..Default::default() };
}

/// Mensagens depois da de número `desde`.
pub fn ler(d: &Dado, desde: u64) -> Value {
    let c = d.lock().unwrap();
    // Se o programa reabriu, a contagem do celular está à frente: manda tudo de novo.
    let desde = if desde > c.total { 0 } else { desde };
    let novas: Vec<_> = c.msgs.iter().filter(|m| m["n"].as_u64() > Some(desde)).collect();
    json!({ "canal": c.canal, "ligado": c.ligado, "total": c.total, "msgs": novas })
}

fn mensagem(linha: &str) -> Option<(String, String, String)> {
    let (tags, resto) = linha.strip_prefix('@').and_then(|l| l.split_once(' ')).unwrap_or(("", linha));
    let (antes, texto) = resto.split_once(" PRIVMSG ")?;
    let texto = texto.split_once(" :")?.1;
    let tag = |n: &str| tags.split(';').find_map(|t| t.strip_prefix(n)).unwrap_or("").to_string();
    let nome = Some(tag("display-name=")).filter(|n| !n.is_empty()).unwrap_or_else(|| antes.trim_start_matches(':').split('!').next().unwrap_or("").into());
    // "/me fulano" chega como \u{1}ACTION fulano\u{1}
    let texto = texto.trim_matches('\u{1}').trim_start_matches("ACTION ").to_string();
    Some((nome, tag("color="), texto))
}

fn ouvir(d: &Dado, canal: &str) -> std::io::Result<()> {
    let fim = || std::io::Error::from(ErrorKind::NotFound);
    let end = ("irc.chat.twitch.tv", 6667).to_socket_addrs()?.next().ok_or_else(fim)?;
    let mut tcp = TcpStream::connect_timeout(&end, Duration::from_secs(5))?;
    tcp.set_read_timeout(Some(Duration::from_secs(2)))?;
    write!(tcp, "CAP REQ :twitch.tv/tags\r\nNICK justinfan{}\r\nJOIN #{canal}\r\n", 10000 + std::process::id() % 80000)?;
    let mut leitor = BufReader::new(tcp.try_clone()?);
    let mut bytes = vec![];
    let mut ultima = Instant::now();
    loop {
        if d.lock().unwrap().canal != canal {
            return Ok(());
        }
        match leitor.read_until(b'\n', &mut bytes) {
            Ok(0) => return Err(fim()),
            Ok(_) => {}
            // Sem novidade: o que já chegou da linha continua guardado em `bytes`.
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                // A Twitch manda PING a cada 5 minutos; muito silêncio é conexão morta.
                if ultima.elapsed() > Duration::from_secs(400) { return Err(fim()); }
                continue;
            }
            Err(e) => return Err(e),
        }
        ultima = Instant::now();
        let linha = String::from_utf8_lossy(&bytes).trim_end().to_string();
        bytes.clear();
        if let Some(p) = linha.strip_prefix("PING") {
            write!(tcp, "PONG{p}\r\n")?;
        } else if linha.contains(" 366 ") {
            d.lock().unwrap().ligado = true; // entrou no canal
        } else if let Some((nome, cor, texto)) = mensagem(&linha) {
            let mut c = d.lock().unwrap();
            if c.canal == canal {
                c.total += 1;
                let n = c.total;
                c.msgs.push_back(json!({ "n": n, "nome": nome, "cor": cor, "texto": texto }));
                if c.msgs.len() > 40 { c.msgs.pop_front(); }
            }
        }
    }
}

pub fn rodar(d: Dado) {
    let mut avisado = false; // não repete a mesma queda a cada tentativa
    loop {
        let canal = d.lock().unwrap().canal.clone();
        if canal.is_empty() {
            avisado = false;
        } else if let Err(e) = ouvir(&d, &canal) {
            let caiu = std::mem::take(&mut d.lock().unwrap().ligado);
            if caiu || !avisado { crate::log::anotar(&format!("Twitch: sem conexão ({:?})", e.kind())); }
            avisado = true;
            thread::sleep(Duration::from_secs(8));
        }
        thread::sleep(Duration::from_secs(1));
    }
}
