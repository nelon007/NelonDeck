//! Fala com o celular pelo cabo, usando o adb oficial do Google.
//! Os textos daqui são traduzidos na página, por tela/textos.js.
use crate::{config::pasta, PORTA};
use serde_json::{json, Value};
use std::{collections::HashSet, fs, os::windows::process::CommandExt, path::PathBuf, process::Command, sync::{Arc, Mutex}, thread, time::Duration};

const APP: &str = "br.painel";
const APK: &[u8] = include_bytes!("../android/NelonDeck.apk");
const ADB_ZIP: &str = "https://dl.google.com/android/repository/platform-tools-latest-windows.zip";

/// O que a página de instalação mostra: { adb, aparelhos: [{ modelo, situacao }], ocupado, texto }
pub type Situacao = Arc<Mutex<Value>>;

pub fn nova() -> Situacao {
    Arc::new(Mutex::new(json!({ "adb": adb().exists(), "aparelhos": [], "ocupado": false, "texto": "" })))
}

fn adb() -> PathBuf {
    pasta().join("ferramentas").join("platform-tools").join("adb.exe")
}

fn rodar(programa: PathBuf, args: &[&str]) -> (bool, String) {
    match Command::new(programa).args(args).creation_flags(0x0800_0000).output() { // sem janela
        Ok(o) => (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))),
        Err(e) => (false, e.to_string()),
    }
}

/// (série, situação, modelo) dos celulares no cabo. Emuladores e aparelhos por Wi-Fi ficam de fora.
fn no_cabo() -> Vec<(String, String, String)> {
    rodar(adb(), &["devices", "-l"]).1.lines().skip_while(|l| !l.starts_with("List of")).skip(1).filter_map(|l| {
        let mut p = l.split_whitespace();
        let (serie, sit) = (p.next()?.to_string(), p.next()?.to_string());
        let modelo = p.find_map(|x| x.strip_prefix("model:")).unwrap_or("").replace('_', " ");
        (!serie.starts_with("emulator-") && !serie.contains(':')).then_some((serie, sit, modelo))
    }).collect()
}

fn ligar(serie: &str) {
    let p = format!("tcp:{PORTA}");
    rodar(adb(), &["-s", serie, "reverse", &p, &p]);
}

/// Mantém o cabo ligado ao painel em todo celular que tem o app. Nos outros, não mexe.
pub fn vigiar(sit: Situacao) {
    let mut com_app: HashSet<String> = HashSet::new();
    let mut antes = String::new();
    loop {
        if adb().exists() {
            let l = no_cabo();
            com_app.retain(|s| l.iter().any(|a| &a.0 == s));
            for (serie, estado, _) in &l {
                if estado == "device" && (com_app.contains(serie) || rodar(adb(), &["-s", serie, "shell", "pm", "path", APP]).1.contains("package:")) {
                    com_app.insert(serie.clone());
                    ligar(serie);
                }
            }
            let agora: Vec<_> = l.iter().map(|a| format!("{} ({}{})", a.2, a.1, if com_app.contains(&a.0) { ", com o app" } else { "" })).collect();
            let agora = agora.join(", ");
            if agora != antes { crate::log::anotar(&format!("Celular no cabo: {}", if agora.is_empty() { "nenhum" } else { &agora })); }
            antes = agora;
            let mut s = sit.lock().unwrap();
            s["adb"] = true.into();
            // O número de série não sai daqui.
            s["aparelhos"] = l.iter().map(|a| json!({ "modelo": a.2, "situacao": a.1, "app": com_app.contains(&a.0) })).collect();
        }
        thread::sleep(Duration::from_secs(5));
    }
}

fn baixar_adb() -> Result<(), String> {
    let dir = pasta().join("ferramentas");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let zip = dir.join("adb.zip");
    let sis = PathBuf::from(std::env::var("SystemRoot").unwrap_or_default()).join("System32");
    let (z, d) = (zip.to_string_lossy(), dir.to_string_lossy());
    let ok = rodar(sis.join("curl.exe"), &["-L", "--fail", "-s", "-o", &z, ADB_ZIP]).0 && rodar(sis.join("tar.exe"), &["-xf", &z, "-C", &d]).0;
    let _ = fs::remove_file(&zip);
    if ok && adb().exists() { Ok(()) } else { Err("Não consegui baixar a ferramenta do Google. Confira a internet e tente de novo.".into()) }
}

fn instalar_app() -> Result<String, String> {
    let l = no_cabo();
    let (serie, estado, _) = match l.as_slice() {
        [] => return Err("Nenhum celular no cabo. Confira a Depuração USB e se o cabo passa dados.".into()),
        [um] => um,
        _ => return Err("Deixe só um celular conectado para instalar.".into()),
    };
    if estado != "device" {
        return Err("Celular encontrado. Aceite o aviso \"Permitir depuração USB\" na tela dele e marque \"Sempre permitir\".".into());
    }
    let apk = pasta().join("NelonDeck.apk");
    fs::write(&apk, APK).map_err(|e| e.to_string())?;
    let (ok, saida) = rodar(adb(), &["-s", serie, "install", "-r", &apk.to_string_lossy()]);
    let _ = fs::remove_file(&apk);
    if !ok {
        return Err(if saida.contains("USER_RESTRICTED") {
            "O celular bloqueou. Nas Opções do desenvolvedor, ligue também \"Instalar via USB\" (comum em Xiaomi).".into()
        } else if saida.contains("UPDATE_INCOMPATIBLE") {
            "Já existe outra versão do app no celular. Desinstale e tente de novo.".into()
        } else if saida.contains("STORAGE") {
            "O celular está sem espaço livre.".into()
        } else {
            format!("O celular recusou a instalação.\n{}", saida.lines().rev().find(|l| l.contains("Failure") || l.contains("failed")).unwrap_or("").trim())
        });
    }
    ligar(serie);
    rodar(adb(), &["-s", serie, "shell", "am", "start", "-n", &format!("{APP}/.Tela")]);
    Ok("Pronto! O NelonDeck está aberto no celular.".into())
}

/// Botão da página: na primeira vez baixa o adb; depois instala o app.
pub fn preparar(sit: Situacao) -> bool {
    {
        let mut s = sit.lock().unwrap();
        if s["ocupado"] == true {
            return false;
        }
        s["ocupado"] = true.into();
        s["texto"] = if adb().exists() { "Instalando no celular. Olhe a tela dele, pode pedir confirmação." } else { "Baixando a ferramenta do Google." }.into();
    }
    thread::spawn(move || {
        let r = if adb().exists() { instalar_app() } else { baixar_adb().map(|_| "Ferramenta pronta. Conecte o celular e aceite o aviso na tela dele.".into()) };
        let mut s = sit.lock().unwrap();
        s["ocupado"] = false.into();
        s["adb"] = adb().exists().into();
        if let Err(e) = &r { crate::log::anotar(&format!("Instalação: {}", e.replace('\n', " "))); }
        s["texto"] = r.unwrap_or_else(|e| e).into();
    });
    true
}
