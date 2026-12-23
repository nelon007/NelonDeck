//! Uso e temperatura da placa AMD, pela biblioteca que já vem com o driver (atiadlxx.dll).
//! Não instala driver e não toca em nenhum jogo.
use std::{ffi::c_void, ptr::null_mut};
use windows::{
    core::{s, w},
    Win32::System::{
        Com::CoTaskMemAlloc,
        LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32},
    },
};

// Números dos sensores no driver (ADL_PMLOG_...)
const TEMPERATURA: usize = 8; // TEMPERATURE_EDGE
const LIDOS: [(&str, usize); 6] = [
    ("temp", TEMPERATURA),
    ("gpu", 19),      // INFO_ACTIVITY_GFX, em %
    ("gpu_mhz", 1),   // CLK_GFXCLK
    ("gpu_rpm", 14),  // FAN_RPM
    ("gpu_w", 23),    // ASIC_POWER
    ("gpu_max", 27),  // TEMPERATURE_HOTSPOT
];

#[repr(C)]
struct Sensores {
    tamanho: i32,
    s: [[i32; 2]; 256], // [suportado, valor]
}
type Consultar = unsafe extern "system" fn(*mut c_void, i32, *mut Sensores) -> i32;

pub struct Placa {
    ctx: *mut c_void,
    consultar: Consultar,
    indice: i32,
}

unsafe extern "system" fn alocar(n: i32) -> *mut c_void {
    CoTaskMemAlloc(n as usize)
}

impl Placa {
    pub fn abrir() -> Option<Placa> {
        unsafe {
            let dll = LoadLibraryExW(w!("atiadlxx.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            type Criar = unsafe extern "system" fn(
                unsafe extern "system" fn(i32) -> *mut c_void,
                i32,
                *mut *mut c_void,
            ) -> i32;
            type Quantas = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
            let criar: Criar = std::mem::transmute(GetProcAddress(dll, s!("ADL2_Main_Control_Create"))?);
            let quantas: Quantas = std::mem::transmute(GetProcAddress(dll, s!("ADL2_Adapter_NumberOfAdapters_Get"))?);
            let consultar: Consultar = std::mem::transmute(GetProcAddress(dll, s!("ADL2_New_QueryPMLogData_Get"))?);
            let (mut ctx, mut n) = (null_mut(), 0);
            if criar(alocar, 1, &mut ctx) != 0 || quantas(ctx, &mut n) != 0 {
                return None;
            }
            (0..n).map(|indice| Placa { ctx, consultar, indice }).find(|p| p.ler().is_some())
        }
    }

    /// Nome e valor de cada sensor; None no que esta placa não informa.
    pub fn ler(&self) -> Option<Vec<(&'static str, Option<i32>)>> {
        let mut d = Sensores { tamanho: std::mem::size_of::<Sensores>() as i32, s: [[0; 2]; 256] };
        let ok = unsafe { (self.consultar)(self.ctx, self.indice, &mut d) } == 0;
        (ok && d.s[TEMPERATURA][0] != 0).then(|| LIDOS.iter().map(|&(n, i)| (n, (d.s[i][0] != 0).then_some(d.s[i][1]))).collect())
    }
}
