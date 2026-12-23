//! Ícone perto do relógio e o menu dele.
use windows::{
    core::{w, HSTRING, PCWSTR},
    Win32::{
        Foundation::*,
        Globalization::GetUserDefaultUILanguage,
        System::{LibraryLoader::GetModuleHandleW, Registry::*},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

const CLIQUE: u32 = WM_APP + 1;
const INICIO: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");

/// Escolhe o texto pelo idioma do Windows.
pub fn tr<'a>(pt: &'a str, en: &'a str, es: &'a str) -> &'a str {
    match unsafe { GetUserDefaultUILanguage() } & 0x3ff { // idioma principal, sem o país
        0x16 => pt,
        0x0a => es,
        _ => en,
    }
}

pub fn aviso(t: &str) {
    unsafe { MessageBoxW(None, &HSTRING::from(t), w!("NelonDeck"), MB_OK | MB_ICONINFORMATION); }
}

fn executar(alvo: &str) {
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(alvo), None, None, SW_SHOWNORMAL); }
}

/// Abre uma página do painel no navegador do PC.
pub fn abrir(pagina: &str) {
    executar(&format!("http://127.0.0.1:{}/{pagina}", crate::PORTA));
}

pub fn inicia_junto() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, INICIO, w!("NelonDeck"), RRF_RT_REG_SZ, None, None, None).is_ok() }
}

pub fn mudar_inicio(sim: bool) -> bool {
    unsafe {
        if !sim {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, INICIO, w!("NelonDeck"));
        } else if let Ok(p) = std::env::current_exe() {
            let v: Vec<u16> = format!("\"{}\"\0", p.display()).encode_utf16().collect();
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, INICIO, w!("NelonDeck"), REG_SZ.0, Some(v.as_ptr() as _), (v.len() * 2) as u32);
        }
    }
    inicia_junto() == sim
}

unsafe extern "system" fn janela(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == CLIQUE && matches!(lp.0 as u32, WM_LBUTTONUP | WM_RBUTTONUP) {
        if let Ok(menu) = CreatePopupMenu() {
            let marca = if inicia_junto() { MF_CHECKED } else { MF_UNCHECKED };
            let _ = AppendMenuW(menu, MF_STRING, 1, &HSTRING::from(tr("Instalar no celular e ajuda", "Install on phone and help", "Instalar en el móvil y ayuda")));
            let _ = AppendMenuW(menu, MF_STRING, 2, &HSTRING::from(tr("Ver o painel no PC", "View panel on PC", "Ver el panel en el PC")));
            let _ = AppendMenuW(menu, MF_STRING, 3, &HSTRING::from(tr("Pasta de atalhos", "Shortcuts folder", "Carpeta de accesos")));
            let _ = AppendMenuW(menu, MF_STRING, 6, &HSTRING::from(tr("Registro de erros", "Error log", "Registro de errores")));
            let _ = AppendMenuW(menu, MF_STRING | marca, 4, &HSTRING::from(tr("Iniciar com o Windows", "Start with Windows", "Iniciar con Windows")));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
            let _ = AppendMenuW(menu, MF_STRING, 5, &HSTRING::from(tr("Fechar o NelonDeck", "Quit NelonDeck", "Cerrar NelonDeck")));
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            let _ = SetForegroundWindow(h);
            let r = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, None, h, None);
            let _ = DestroyMenu(menu);
            match r.0 {
                1 => abrir("ajuda"),
                2 => abrir(""),
                3 => executar(&crate::jogos::pasta_de_atalhos().to_string_lossy()),
                4 => { mudar_inicio(!inicia_junto()); }
                5 => PostQuitMessage(0),
                6 => { ShellExecuteW(None, w!("open"), w!("notepad.exe"), &HSTRING::from(format!("\"{}\"", crate::log::arquivo().display())), None, SW_SHOWNORMAL); }
                _ => {}
            }
        }
        return LRESULT(0);
    }
    DefWindowProcW(h, msg, wp, lp)
}

pub fn rodar() {
    unsafe {
        let inst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let cls = WNDCLASSW { lpfnWndProc: Some(janela), hInstance: inst, lpszClassName: w!("NelonDeck"), ..Default::default() };
        RegisterClassW(&cls);
        let Ok(h) = CreateWindowExW(WINDOW_EX_STYLE(0), w!("NelonDeck"), w!("NelonDeck"), WINDOW_STYLE(0), 0, 0, 0, 0, None, None, Some(inst), None) else { return };
        // 1 = número do ícone gravado no programa pelo build.rs
        let icone = LoadImageW(Some(inst), PCWSTR(1 as _), IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_DEFAULTCOLOR);
        let mut ic = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: h, uID: 1, uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE, uCallbackMessage: CLIQUE,
            hIcon: icone.map(|i| HICON(i.0)).unwrap_or_default(),
            ..Default::default()
        };
        for (d, c) in ic.szTip.iter_mut().zip("NelonDeck".encode_utf16()) { *d = c; }
        let _ = Shell_NotifyIconW(NIM_ADD, &ic);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
        let _ = Shell_NotifyIconW(NIM_DELETE, &ic);
    }
}
