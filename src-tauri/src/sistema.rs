// O resto do Windows de que o painel precisa: janela, tema, área útil e programas abertos.
use windows::core::w;
use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HWND, RECT};
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::UI::WindowsAndMessaging::*;

pub type Hwnd = *mut core::ffi::c_void;

// A janela é mostrada e escondida sempre por aqui, direto no Windows. Misturar com o
// show/hide do Tauri deixava o estado dele dessincronizado e o painel não fechava mais.
pub fn mostrar(h: Hwnd, ativar: bool) {
    unsafe {
        if ativar {
            let _ = ShowWindow(HWND(h), SW_SHOW);
            let _ = SetForegroundWindow(HWND(h));
        } else {
            let _ = ShowWindow(HWND(h), SW_SHOWNOACTIVATE);
        }
    }
}

pub fn esconder(h: Hwnd) {
    unsafe {
        let _ = ShowWindow(HWND(h), SW_HIDE);
    }
}

/// A janela em primeiro plano é o painel ou uma janela dele (ex.: lista de um menu suspenso)?
pub fn foco_e_meu(h: Hwnd) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        fg.0 == h || GetAncestor(fg, GA_ROOTOWNER).0 == h
    }
}

pub fn visivel(h: Hwnd) -> bool {
    unsafe { IsWindowVisible(HWND(h)).as_bool() }
}

/// Área útil do monitor principal (sem a barra de tarefas), em pixels físicos.
pub fn area_util() -> RECT {
    let mut r = RECT::default();
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut r as *mut _ as _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    r
}

/// Barra de tarefas clara? (decide entre o ícone branco e o preto)
pub fn barra_clara() -> bool {
    let mut valor: u32 = 0;
    let mut tam = 4u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut valor as *mut _ as _),
            Some(&mut tam),
        ) == ERROR_SUCCESS
            && valor == 1
    }
}

/// Nomes dos executáveis em execução, em minúsculas e sem repetição.
pub fn programas() -> Vec<String> {
    let mut v = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return v };
        let mut e = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = Process32FirstW(snap, &mut e).is_ok();
        while ok {
            let fim = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
            v.push(String::from_utf16_lossy(&e.szExeFile[..fim]).to_lowercase());
            ok = Process32NextW(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    v.sort();
    v.dedup();
    v
}

/// Cor de destaque do Windows (a mesma do painel nativo), nos tons de tema escuro e claro.
#[derive(serde::Serialize)]
pub struct Destaque {
    escuro: String,
    claro: String,
}

pub fn destaque() -> Destaque {
    use windows::UI::ViewManagement::{UIColorType, UISettings};
    let hex = |t| {
        UISettings::new()
            .and_then(|s| s.GetColorValue(t))
            .map(|c| format!("#{:02x}{:02x}{:02x}", c.R, c.G, c.B))
    };
    Destaque {
        escuro: hex(UIColorType::AccentLight2).unwrap_or("#4cc2ff".into()),
        claro: hex(UIColorType::AccentDark1).unwrap_or("#005fb8".into()),
    }
}
