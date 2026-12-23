//! CPU, memória, disco e rede, direto do Windows.
use windows::{
    core::w,
    Win32::{
        Foundation::FILETIME,
        NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2},
        Storage::FileSystem::GetDiskFreeSpaceExW,
        System::{Performance::*, Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD}, SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX}, Threading::GetSystemTimes},
    },
};

/// (tempo parado, tempo total) somando todos os núcleos.
pub fn cpu() -> (u64, u64) {
    let (mut p, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    unsafe { let _ = GetSystemTimes(Some(&mut p), Some(&mut k), Some(&mut u)); }
    let n = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
    (n(p), n(k) + n(u)) // o tempo do sistema já inclui o parado
}

/// (usada, total) em bytes
pub fn memoria() -> (u64, u64) {
    let mut m = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe { let _ = GlobalMemoryStatusEx(&mut m); }
    (m.ullTotalPhys - m.ullAvailPhys, m.ullTotalPhys)
}

pub fn disco_livre() -> Option<u64> {
    let mut l = 0;
    unsafe { GetDiskFreeSpaceExW(w!("C:\\"), None, None, Some(&mut l)).ok()?; }
    Some(l)
}

/// Total de bytes (recebidos, enviados) de cada placa de rede.
pub fn rede() -> Vec<(u64, u64, u64)> {
    unsafe {
        let mut t: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut t).0 != 0 || t.is_null() {
            return vec![];
        }
        let l = std::slice::from_raw_parts((*t).Table.as_ptr(), (*t).NumEntries as usize);
        let r = l.iter().filter(|i| i.Type != 24).map(|i| (i.InterfaceLuid.Value, i.InOctets, i.OutOctets)).collect(); // 24 = interna do PC
        FreeMibTable(t as _);
        r
    }
}

/// Clock atual da CPU, com a mesma conta do Gerenciador de Tarefas: clock base x desempenho em %.
pub struct Clock {
    consulta: PDH_HQUERY,
    contador: PDH_HCOUNTER,
    base: f64,
}

impl Clock {
    pub fn abrir() -> Option<Clock> {
        unsafe {
            let (mut mhz, mut n) = (0u32, 4u32);
            RegGetValueW(HKEY_LOCAL_MACHINE, w!("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0"), w!("~MHz"), RRF_RT_REG_DWORD, None, Some(&mut mhz as *mut _ as _), Some(&mut n)).ok().ok()?;
            let mut c = Clock { consulta: Default::default(), contador: Default::default(), base: mhz as f64 };
            if PdhOpenQueryW(None, 0, &mut c.consulta) != 0
                || PdhAddEnglishCounterW(c.consulta, w!("\\Processor Information(_Total)\\% Processor Performance"), 0, &mut c.contador) != 0 {
                return None;
            }
            PdhCollectQueryData(c.consulta);
            Some(c)
        }
    }

    /// 0x8000 = PDH_FMT_NOCAP100: sem ele o turbo ficaria preso em 100% do clock base.
    pub fn mhz(&self) -> Option<i32> {
        unsafe {
            let mut v = PDH_FMT_COUNTERVALUE::default();
            if PdhCollectQueryData(self.consulta) != 0 || PdhGetFormattedCounterValue(self.contador, PDH_FMT(PDH_FMT_DOUBLE.0 | 0x8000), None, &mut v) != 0 {
                return None;
            }
            Some((self.base * v.Anonymous.doubleValue / 100.0) as i32).filter(|m| *m > 0)
        }
    }
}
