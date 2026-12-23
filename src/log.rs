//! Registro simples para quem quiser relatar um erro. Fica só neste PC.
//! Nunca gravar aqui: senha, canal, nome de jogo, número de série ou pastas do usuário.
use crate::config::pasta;
use std::{fs, io::Write, path::PathBuf};
use windows::Win32::System::SystemInformation::GetLocalTime;

pub fn arquivo() -> PathBuf {
    pasta().join("nelondeck.log")
}

pub fn anotar(texto: &str) {
    let h = unsafe { GetLocalTime() };
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(arquivo()) {
        let _ = write!(f, "{:02}/{:02} {:02}:{:02}:{:02}  {texto}\r\n", h.wDay, h.wMonth, h.wHour, h.wMinute, h.wSecond);
    }
}

pub fn iniciar() {
    if fs::metadata(arquivo()).is_ok_and(|m| m.len() > 200_000) {
        let _ = fs::remove_file(arquivo());
    }
    anotar(concat!("NelonDeck ", env!("CARGO_PKG_VERSION"), " aberto"));
    std::panic::set_hook(Box::new(|p| {
        // Só arquivo e linha: a mensagem do erro pode ter dados do usuário.
        let l = p.location().map(|l| format!("{}:{}", l.file().rsplit(['/', '\\']).next().unwrap_or(""), l.line())).unwrap_or_default();
        anotar(&format!("ERRO interno em {l}"));
    }));
}
