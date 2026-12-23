//! Conversa com o OBS pelo WebSocket que já vem nele (só neste PC).
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    net::{SocketAddr, TcpStream},
    sync::{mpsc::{Receiver, RecvTimeoutError}, Arc, Mutex},
    time::{Duration, Instant},
};
use windows::Win32::{Foundation::CloseHandle, System::Diagnostics::ToolHelp::*};
use tungstenite::{client, Message, WebSocket};

pub enum Pedido {
    Cena(String),
    Live(bool),
}
type Ws = WebSocket<TcpStream>;
type Res<T> = Result<T, Box<dyn std::error::Error>>;

fn hash(s: String) -> String {
    B64.encode(Sha256::digest(s.as_bytes()))
}

fn receber(ws: &mut Ws, op: i64) -> Res<Value> {
    let limite = Instant::now() + Duration::from_secs(5);
    while Instant::now() < limite {
        match ws.read()? {
            Message::Text(t) => {
                let v: Value = serde_json::from_str(&t)?;
                if v["op"] == op {
                    return Ok(v["d"].clone());
                }
            }
            Message::Close(Some(f)) if u16::from(f.code) == 4009 => return Err("senha".into()),
            _ => {}
        }
    }
    Err("sem resposta".into())
}

/// Porta e senha que o próprio OBS guardou neste PC. A do config.json só vale se ele não tiver.
fn ajustes(senha: &str) -> (u16, String) {
    let arq = std::path::PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("obs-studio/plugin_config/obs-websocket/config.json");
    let v: Value = std::fs::read_to_string(arq).ok().and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()).unwrap_or(Value::Null);
    let do_obs = v["server_password"].as_str().filter(|s| !s.is_empty()).unwrap_or(senha).to_string();
    (v["server_port"].as_u64().unwrap_or(4455) as u16, do_obs)
}

/// Só olha a lista de nomes de programas abertos; não abre nem lê nenhum deles.
fn obs_aberto() -> bool {
    unsafe {
        let Ok(l) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return false };
        let mut p = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut achou = false;
        let mut ha = Process32FirstW(l, &mut p).is_ok();
        while ha && !achou {
            achou = String::from_utf16_lossy(&p.szExeFile).to_lowercase().starts_with("obs64.exe");
            ha = Process32NextW(l, &mut p).is_ok();
        }
        let _ = CloseHandle(l);
        achou
    }
}

fn conectar(senha: &str) -> Res<Ws> {
    let (porta, senha) = ajustes(senha);
    let tcp = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], porta)), Duration::from_secs(1))?;
    tcp.set_read_timeout(Some(Duration::from_secs(3)))?;
    tcp.set_write_timeout(Some(Duration::from_secs(3)))?;
    let (mut ws, _) = client(format!("ws://127.0.0.1:{porta}"), tcp).map_err(|e| e.to_string())?;
    let ola = receber(&mut ws, 0)?;
    let mut id = json!({ "rpcVersion": 1, "eventSubscriptions": 0 });
    if let (Some(sal), Some(des)) = (ola["authentication"]["salt"].as_str(), ola["authentication"]["challenge"].as_str()) {
        id["authentication"] = hash(hash(format!("{senha}{sal}")) + des).into();
    }
    ws.send(Message::text(json!({ "op": 1, "d": id }).to_string()))?;
    receber(&mut ws, 2)?;
    Ok(ws)
}

fn pedir(ws: &mut Ws, tipo: &str, dados: Value) -> Res<Value> {
    ws.send(Message::text(json!({ "op": 6, "d": { "requestType": tipo, "requestId": tipo, "requestData": dados } }).to_string()))?;
    Ok(receber(ws, 7)?["responseData"].clone())
}

fn estado(ws: &mut Ws) -> Res<Value> {
    let c = pedir(ws, "GetSceneList", json!({}))?;
    let l = pedir(ws, "GetStreamStatus", json!({}))?;
    // O OBS devolve a lista de baixo para cima.
    let cenas: Vec<_> = c["scenes"].as_array().into_iter().flatten().rev().map(|x| x["sceneName"].clone()).collect();
    Ok(json!({ "ligado": true, "cena": c["currentProgramSceneName"], "cenas": cenas, "ao_vivo": l["outputActive"] }))
}

pub fn rodar(senha: String, fila: Receiver<Pedido>, saida: Arc<Mutex<Value>>) {
    let mut ws: Option<Ws> = None;
    let mut antes = "";
    loop {
        if ws.is_none() {
            match conectar(&senha) {
                Ok(w) => {
                    ws = Some(w);
                    if antes != "conectado" { crate::log::anotar("OBS: conectado"); }
                    antes = "conectado";
                }
                Err(e) => {
                    let motivo = if e.to_string() == "senha" { "senha" } else if obs_aberto() { "desativado" } else { "fechado" };
                    if antes != motivo { crate::log::anotar(&format!("OBS: {motivo}")); }
                    antes = motivo;
                    *saida.lock().unwrap() = json!({ "ligado": false, "motivo": motivo });
                }
            }
        }
        if let Some(w) = ws.as_mut() {
            match estado(w) {
                Ok(v) => *saida.lock().unwrap() = v,
                Err(_) => { ws = None; std::thread::sleep(Duration::from_secs(1)); continue; }
            }
        }
        let espera = if ws.is_some() { 2 } else { 5 };
        match fila.recv_timeout(Duration::from_secs(espera)) {
            Ok(p) => if let Some(w) = ws.as_mut() {
                let r = match p {
                    Pedido::Cena(n) => pedir(w, "SetCurrentProgramScene", json!({ "sceneName": n })),
                    Pedido::Live(true) => pedir(w, "StartStream", json!({})),
                    Pedido::Live(false) => pedir(w, "StopStream", json!({})),
                };
                if r.is_err() { ws = None; }
            },
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}
