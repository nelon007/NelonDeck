//! Microfone, volume e som do Discord, pelo mixer do próprio Windows.
use windows::{
    core::{Interface, Result},
    Win32::{
        Media::Audio::{Endpoints::IAudioEndpointVolume, *},
        System::Com::*,
    },
};

/// Chamar uma vez em cada thread que usa este módulo.
pub fn iniciar() {
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
}

fn aparelhos() -> Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn padrao(tipo: EDataFlow, papel: ERole) -> Result<IAudioEndpointVolume> {
    unsafe { aparelhos()?.GetDefaultAudioEndpoint(tipo, papel)?.Activate(CLSCTX_ALL, None) }
}

fn ativos(tipo: EDataFlow) -> Result<Vec<IMMDevice>> {
    unsafe {
        let l = aparelhos()?.EnumAudioEndpoints(tipo, DEVICE_STATE_ACTIVE)?;
        (0..l.GetCount()?).map(|i| l.Item(i)).collect()
    }
}

pub fn mic_mudo() -> Result<bool> {
    unsafe { Ok(padrao(eCapture, eCommunications)?.GetMute()?.as_bool()) }
}

/// Muta todos os microfones ligados: o Discord pode estar usando um que não é o padrão.
pub fn mutar_mic(mudo: bool) -> Result<()> {
    for d in ativos(eCapture)? {
        unsafe { d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)?.SetMute(mudo, std::ptr::null())?; }
    }
    Ok(())
}

pub fn volume() -> Result<i32> {
    unsafe { Ok((padrao(eRender, eConsole)?.GetMasterVolumeLevelScalar()? * 100.0).round() as i32) }
}

pub fn mudar_volume(v: i32) -> Result<()> {
    unsafe { padrao(eRender, eConsole)?.SetMasterVolumeLevelScalar(v.clamp(0, 100) as f32 / 100.0, std::ptr::null()) }
}

/// Acha o Discord pelo nome da sessão de som, sem abrir nenhum processo.
fn discord() -> Result<Vec<ISimpleAudioVolume>> {
    let mut achados = vec![];
    for d in ativos(eRender)? {
        unsafe {
            let l = d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)?.GetSessionEnumerator()?;
            for i in 0..l.GetCount()? {
                let s: IAudioSessionControl2 = l.GetSession(i)?.cast()?;
                let Ok(p) = s.GetSessionIdentifier() else { continue };
                let nome = p.to_string().unwrap_or_default().to_lowercase();
                CoTaskMemFree(Some(p.0 as _));
                if nome.contains("\\discord.exe") {
                    achados.push(s.cast()?);
                }
            }
        }
    }
    Ok(achados)
}

/// None = Discord sem som aberto no momento.
pub fn discord_mudo() -> Option<bool> {
    let l = discord().ok()?;
    if l.is_empty() {
        return None;
    }
    Some(l.iter().all(|s| unsafe { s.GetMute().map(|b| b.as_bool()).unwrap_or(false) }))
}

pub fn mutar_discord(mudo: bool) -> Result<()> {
    for s in discord()? {
        unsafe { s.SetMute(mudo, std::ptr::null())?; }
    }
    Ok(())
}
