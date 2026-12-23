//! Ajustes do usuário, em %APPDATA%\\NelonDeck. Se houver um config.json ao lado do programa, vale a pasta dele.
use serde_json::{json, Value};
use std::{env, fs, path::PathBuf};

pub fn pasta() -> PathBuf {
    let ao_lado = env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)).unwrap_or_default();
    if ao_lado.join("config.json").exists() {
        return ao_lado;
    }
    let p = PathBuf::from(env::var("APPDATA").unwrap_or_default()).join("NelonDeck");
    let _ = fs::create_dir_all(&p);
    p
}

fn padrao() -> Value {
    let jogo = |nome: &str, id: &str| json!({ "id": id, "nome": nome, "abrir": format!("steam://rungameid/{id}") });
    let mut atalhos = vec![jogo("CS2", "730"), jogo("PUBG", "578080"), jogo("ARK", "346110")];
    atalhos.extend(crate::jogos::fixos());
    json!({ "tema": "tatico", "obs_senha": "", "twitch": "", "atalhos": atalhos })
}

pub fn gravar(v: &Value) -> bool {
    fs::write(pasta().join("config.json"), serde_json::to_string_pretty(v).unwrap()).is_ok()
}

/// (ajustes, primeira vez)
pub fn ler() -> Result<(Value, bool), String> {
    let arq = pasta().join("config.json");
    if !arq.exists() {
        let v = padrao();
        return if gravar(&v) { Ok((v, true)) } else { Err("Não consegui criar o config.json.".into()) };
    }
    let txt = fs::read_to_string(&arq).map_err(|e| e.to_string())?;
    // O Bloco de Notas pode gravar um BOM no começo do arquivo.
    serde_json::from_str(txt.trim_start_matches('\u{feff}')).map(|v| (v, false)).map_err(|e| format!("config.json com erro: {e}"))
}
