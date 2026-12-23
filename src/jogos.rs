//! O que pode virar atalho: apps fixos, jogos instalados na Steam e o que estiver na pasta "atalhos".
use crate::config::pasta;
use serde_json::{json, Value};
use std::{fs, path::PathBuf};
use windows::{core::w, Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ}};

fn steam() -> Option<PathBuf> {
    let mut b = [0u16; 520];
    let mut n = (b.len() * 2) as u32;
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Valve\\Steam"), w!("SteamPath"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)).ok().ok()?;
    }
    let s = String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)]);
    Some(PathBuf::from(s.replace('/', "\\")))
}

/// Valores de uma chave nos arquivos da Steam, que têm linhas `"chave"  "valor"`.
fn valores<'a>(txt: &'a str, chave: &'a str) -> impl Iterator<Item = String> + 'a {
    txt.lines().filter_map(move |l| {
        let p: Vec<_> = l.trim().splitn(5, '"').collect(); // ["", chave, espaço, valor, resto]
        (p.len() == 5 && p[1].eq_ignore_ascii_case(chave)).then(|| p[3].replace("\\\\", "\\"))
    })
}

fn apelido(id: &str, nome: &str) -> String {
    match id {
        "730" => "CS2".into(),
        "578080" => "PUBG".into(),
        "346110" => "ARK".into(),
        "2399830" => "ARK Ascended".into(),
        _ => nome.replace(['™', '®'], ""),
    }
}

fn da_steam() -> Vec<Value> {
    let Some(raiz) = steam() else { return vec![] };
    let mut bibliotecas = vec![raiz.clone()];
    if let Ok(t) = fs::read_to_string(raiz.join("steamapps").join("libraryfolders.vdf")) {
        bibliotecas.extend(valores(&t, "path").map(PathBuf::from));
    }
    let mut l: Vec<(String, String)> = vec![];
    for arq in bibliotecas.iter().filter_map(|b| fs::read_dir(b.join("steamapps")).ok()).flatten().flatten() {
        let nome_arq = arq.file_name().to_string_lossy().to_lowercase();
        if !(nome_arq.starts_with("appmanifest_") && nome_arq.ends_with(".acf")) {
            continue;
        }
        let Ok(t) = fs::read_to_string(arq.path()) else { continue };
        let (Some(id), Some(nome)) = (valores(&t, "appid").next(), valores(&t, "name").next()) else { continue };
        let interno = ["228980", "1905180"].contains(&id.as_str()) || nome.starts_with("Proton") || nome.starts_with("Steam Linux");
        if !interno && id.bytes().all(|c| c.is_ascii_digit()) && !l.iter().any(|j| j.0 == id) {
            l.push((id, nome));
        }
    }
    l.sort_by_key(|j| j.1.to_lowercase());
    l.into_iter().map(|(id, nome)| json!({ "id": id, "nome": apelido(&id, &nome), "abrir": format!("steam://rungameid/{id}") })).collect()
}

/// Para jogos fora da Steam: basta colocar o atalho deles na pasta "atalhos".
pub fn pasta_de_atalhos() -> PathBuf {
    let p = pasta().join("atalhos");
    let _ = fs::create_dir_all(&p);
    p
}

fn da_pasta() -> Vec<Value> {
    fs::read_dir(pasta_de_atalhos()).into_iter().flatten().flatten().map(|a| a.path())
        .filter(|a| a.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk") || e.eq_ignore_ascii_case("url")))
        .map(|a| {
            let nome = a.file_stem().unwrap_or_default().to_string_lossy().replace(" - Atalho", "");
            json!({ "id": format!("pasta:{nome}").to_lowercase(), "nome": nome, "abrir": a.to_string_lossy() })
        }).collect()
}

pub fn fixos() -> Vec<Value> {
    vec![
        json!({ "id": "steam", "nome": "Steam", "abrir": "steam://open/main" }),
        json!({ "id": "discord", "nome": "Discord", "abrir": "%LOCALAPPDATA%/Discord/Update.exe", "opcoes": "--processStart Discord.exe" }),
        json!({ "id": "1905180", "nome": "OBS", "abrir": "steam://rungameid/1905180" }),
        json!({ "id": "internet", "nome": "Internet", "abrir": "https://www.google.com" }),
    ]
}

pub fn todos() -> Vec<Value> {
    [da_steam(), da_pasta(), fixos()].concat()
}

pub fn id(a: &Value) -> String {
    let abrir = a["abrir"].as_str().unwrap_or("");
    abrir.strip_prefix("steam://rungameid/").or(a["id"].as_str()).or(a["nome"].as_str()).unwrap_or("").to_lowercase()
}

/// O jogo que dá nome ao tema. No ARK, vale o que estiver instalado.
pub fn do_tema(tema: &str) -> Value {
    let id = match tema {
        "sobrevivencia" => "578080",
        "jurassico" if da_steam().iter().any(|j| j["id"] == "2399830") => "2399830",
        "jurassico" => "346110",
        _ => "730",
    };
    json!({ "abrir": format!("steam://rungameid/{id}") })
}
