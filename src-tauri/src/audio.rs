// Áudio do Windows: lista as saídas ativas, troca a saída padrão e mexe no volume.
// O Windows não tem API pública para trocar o padrão; IPolicyConfig é a
// interface interna que o próprio painel de som do Windows usa.
#![allow(non_snake_case)]
use windows::core::{
    interface, IUnknown, IUnknown_Vtbl, Interface, Result, GUID, HRESULT, HSTRING,
    PCWSTR,
};
use windows::Win32::Foundation::S_OK;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;

type P = *mut core::ffi::c_void;

#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    // Só SetDefaultEndpoint é usado; os outros existem para manter a ordem da vtable.
    unsafe fn GetMixFormat(&self, a: PCWSTR, b: P) -> HRESULT;
    unsafe fn GetDeviceFormat(&self, a: PCWSTR, b: i32, c: P) -> HRESULT;
    unsafe fn ResetDeviceFormat(&self, a: PCWSTR) -> HRESULT;
    unsafe fn SetDeviceFormat(&self, a: PCWSTR, b: P, c: P) -> HRESULT;
    unsafe fn GetProcessingPeriod(&self, a: PCWSTR, b: i32, c: P, d: P) -> HRESULT;
    unsafe fn SetProcessingPeriod(&self, a: PCWSTR, b: P) -> HRESULT;
    unsafe fn GetShareMode(&self, a: PCWSTR, b: P) -> HRESULT;
    unsafe fn SetShareMode(&self, a: PCWSTR, b: P) -> HRESULT;
    unsafe fn GetPropertyValue(&self, a: PCWSTR, b: P, c: P) -> HRESULT;
    unsafe fn SetPropertyValue(&self, a: PCWSTR, b: P, c: P) -> HRESULT;
    unsafe fn SetDefaultEndpoint(&self, id: PCWSTR, role: ERole) -> HRESULT;
    unsafe fn SetEndpointVisibility(&self, a: PCWSTR, b: i32) -> HRESULT;
}

const CLSID_POLICY_CONFIG: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

#[derive(serde::Serialize, Clone)]
pub struct Dispositivo {
    pub id: String,
    pub nome: String,
    pub padrao: bool,
}

#[derive(serde::Serialize, Clone, Copy, PartialEq)]
pub struct Volume {
    pub nivel: f32,
    pub mudo: bool,
}

fn com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

unsafe fn enumerador() -> Result<IMMDeviceEnumerator> {
    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
}

unsafe fn id_de(d: &IMMDevice) -> Result<String> {
    let p = d.GetId()?;
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0 as _));
    Ok(s)
}

pub fn listar() -> Result<Vec<Dispositivo>> {
    com();
    unsafe {
        let en = enumerador()?;
        let padrao = en
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .and_then(|d| id_de(&d))
            .unwrap_or_default();
        let lista = en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        let mut v = Vec::new();
        for i in 0..lista.GetCount()? {
            let d = lista.Item(i)?;
            let id = id_de(&d)?;
            let nome = d
                .OpenPropertyStore(STGM_READ)?
                .GetValue(&PKEY_Device_FriendlyName)?
                .to_string();
            v.push(Dispositivo { padrao: id == padrao, id, nome });
        }
        Ok(v)
    }
}

pub fn definir(id: &str) -> Result<()> {
    com();
    let w: Vec<u16> = id.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let pc: IPolicyConfig = CoCreateInstance(&CLSID_POLICY_CONFIG, None, CLSCTX_ALL)?;
        for papel in [eConsole, eMultimedia] {
            pc.SetDefaultEndpoint(PCWSTR(w.as_ptr()), papel).ok()?;
        }
    }
    Ok(())
}

unsafe fn controle() -> Result<IAudioEndpointVolume> {
    enumerador()?
        .GetDefaultAudioEndpoint(eRender, eMultimedia)?
        .Activate(CLSCTX_ALL, None)
}

pub fn volume() -> Result<Volume> {
    com();
    unsafe {
        let v = controle()?;
        Ok(Volume { nivel: v.GetMasterVolumeLevelScalar()?, mudo: v.GetMute()?.as_bool() })
    }
}

pub fn definir_volume(nivel: f32) -> Result<Volume> {
    com();
    let nivel = nivel.clamp(0.0, 1.0);
    unsafe {
        let v = controle()?;
        v.SetMasterVolumeLevelScalar(nivel, std::ptr::null())?;
        v.SetMute(false, std::ptr::null())?;
    }
    Ok(Volume { nivel, mudo: false })
}

pub fn alternar_mudo() -> Result<Volume> {
    com();
    unsafe {
        let v = controle()?;
        let mudo = !v.GetMute()?.as_bool();
        v.SetMute(mudo, std::ptr::null())?;
        Ok(Volume { nivel: v.GetMasterVolumeLevelScalar()?, mudo })
    }
}

// ---------- Saída por aplicativo ----------
// Mesma interface interna que Configurações > Som > Mixer de volume usa para
// "Dispositivo de saída" por app (Windows 10 21H2 em diante). O Windows guarda a
// escolha por aplicativo; alguns só trocam quando reiniciam o som.

#[interface("ab3d4648-e242-459f-b02f-541c70306324")]
unsafe trait IAudioPolicyConfigFactory: IUnknown {
    // É um IInspectable: os 3 primeiros são dele (GetIids, GetRuntimeClassName, GetTrustLevel).
    unsafe fn _i0(&self) -> HRESULT;
    unsafe fn _i1(&self) -> HRESULT;
    unsafe fn _i2(&self) -> HRESULT;
    // 19 métodos que não usamos, só para manter a ordem da vtable.
    unsafe fn _0(&self) -> HRESULT;
    unsafe fn _1(&self) -> HRESULT;
    unsafe fn _2(&self) -> HRESULT;
    unsafe fn _3(&self) -> HRESULT;
    unsafe fn _4(&self) -> HRESULT;
    unsafe fn _5(&self) -> HRESULT;
    unsafe fn _6(&self) -> HRESULT;
    unsafe fn _7(&self) -> HRESULT;
    unsafe fn _8(&self) -> HRESULT;
    unsafe fn _9(&self) -> HRESULT;
    unsafe fn _10(&self) -> HRESULT;
    unsafe fn _11(&self) -> HRESULT;
    unsafe fn _12(&self) -> HRESULT;
    unsafe fn _13(&self) -> HRESULT;
    unsafe fn _14(&self) -> HRESULT;
    unsafe fn _15(&self) -> HRESULT;
    unsafe fn _16(&self) -> HRESULT;
    unsafe fn _17(&self) -> HRESULT;
    unsafe fn _18(&self) -> HRESULT;
    unsafe fn SetPersistedDefaultAudioEndpoint(&self, pid: u32, flow: EDataFlow, role: ERole, id: P) -> HRESULT;
    unsafe fn GetPersistedDefaultAudioEndpoint(&self, pid: u32, flow: EDataFlow, role: ERole, id: *mut P) -> HRESULT;
    unsafe fn ClearAllPersistedApplicationDefaultEndpoints(&self) -> HRESULT;
}

const PREFIXO: &str = r"\\?\SWD#MMDEVAPI#";
const SUFIXO: &str = "#{e6327cad-dcec-4949-ae8a-991e976a79d2}";

unsafe fn fabrica() -> Result<IAudioPolicyConfigFactory> {
    windows::Win32::System::WinRT::RoGetActivationFactory(&HSTRING::from("Windows.Media.Internal.AudioPolicyConfig"))
}

#[derive(serde::Serialize, Clone)]
pub struct App {
    pub pid: u32,
    pub nome: String,
    /// Id da saída escolhida para o app; vazio = segue a saída padrão.
    pub saida: String,
    /// Está tocando agora (e não só com o som aberto).
    pub tocando: bool,
}

unsafe fn saida_do_app(f: &IAudioPolicyConfigFactory, pid: u32) -> String {
    let mut raw: P = std::ptr::null_mut();
    if f.GetPersistedDefaultAudioEndpoint(pid, eRender, eMultimedia, &mut raw).is_err() || raw.is_null() {
        return String::new();
    }
    let h: HSTRING = std::mem::transmute(raw); // assume a posse e libera no fim
    let s = h.to_string();
    s.strip_prefix(PREFIXO).and_then(|s| s.strip_suffix(SUFIXO)).unwrap_or(&s).to_string()
}

fn nome_do_processo(pid: u32) -> Option<String> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::*;
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut n = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n).is_ok();
        let _ = CloseHandle(h);
        let caminho = String::from_utf16_lossy(&buf[..n as usize]);
        let nome = std::path::Path::new(&caminho).file_stem()?.to_string_lossy().to_string();
        let mut c = nome.chars();
        ok.then(|| c.next().map(|p| p.to_uppercase().chain(c).collect()).unwrap_or_default())
    }
}

/// Aplicativos com som aberto em qualquer saída (um por programa).
pub fn apps() -> Result<Vec<App>> {
    com();
    let mut v: Vec<App> = Vec::new();
    unsafe {
        let fab = fabrica().ok();
        let lista = enumerador()?.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for i in 0..lista.GetCount()? {
            let Ok(mgr) = lista.Item(i)?.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { continue };
            let sessoes = mgr.GetSessionEnumerator()?;
            for j in 0..sessoes.GetCount()? {
                let Ok(s) = sessoes.GetSession(j).and_then(|s| s.cast::<IAudioSessionControl2>()) else { continue };
                let estado = s.GetState().unwrap_or(AudioSessionStateExpired);
                if s.IsSystemSoundsSession() == S_OK || estado == AudioSessionStateExpired {
                    continue;
                }
                let tocando = estado == AudioSessionStateActive;
                let pid = s.GetProcessId().unwrap_or(0);
                if pid == 0 || v.iter().any(|a| a.pid == pid) {
                    continue;
                }
                let Some(nome) = nome_do_processo(pid) else { continue };
                if let Some(a) = v.iter_mut().find(|a| a.nome == nome) {
                    a.tocando |= tocando;
                    continue;
                }
                let saida = fab.as_ref().map(|f| saida_do_app(f, pid)).unwrap_or_default();
                v.push(App { pid, nome, saida, tocando });
            }
        }
    }
    // Quem está tocando primeiro; depois por nome.
    v.sort_by_key(|a| (!a.tocando, a.nome.to_lowercase()));
    Ok(v)
}

/// Manda o som do app para a saída `id`; vazio volta a seguir a saída padrão.
pub fn rotear(pid: u32, id: &str) -> Result<()> {
    com();
    unsafe {
        let f = fabrica()?;
        let h = (!id.is_empty()).then(|| HSTRING::from(format!("{PREFIXO}{id}{SUFIXO}")));
        let raw: P = h.as_ref().map_or(std::ptr::null_mut(), |s| std::mem::transmute_copy(s));
        for papel in [eMultimedia, eConsole] {
            f.SetPersistedDefaultAudioEndpoint(pid, eRender, papel, raw).ok()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    #[test]
    fn le_apps_e_a_saida_de_cada_um() {
        // Só leitura: lista os apps com som e onde cada um está tocando.
        for a in super::apps().unwrap() {
            println!("app {} (pid {}) -> {}", a.nome, a.pid, if a.saida.is_empty() { "padrão" } else { &a.saida });
        }
        unsafe { super::fabrica().expect("interface de saída por app indisponível") };
    }

    #[test]
    fn roteia_e_desfaz() {
        // Manda um app para a saída onde ele já toca (nada muda no som), confere e desfaz.
        let app = super::apps().unwrap().into_iter().find(|a| a.saida.is_empty()).expect("nenhum app com som");
        let padrao = super::listar().unwrap().into_iter().find(|d| d.padrao).unwrap();
        super::rotear(app.pid, &padrao.id).unwrap();
        let lido = unsafe { super::saida_do_app(&super::fabrica().unwrap(), app.pid) };
        super::rotear(app.pid, "").unwrap();
        let depois = unsafe { super::saida_do_app(&super::fabrica().unwrap(), app.pid) };
        println!("{}: {} -> desfeito '{}'", app.nome, lido, depois);
        assert!(lido.eq_ignore_ascii_case(&padrao.id));
        assert!(depois.is_empty());
    }

    // Reaplica a saída e o volume atuais: exercita as chamadas sem mudar o som.
    #[test]
    fn lista_e_reaplica_padrao_e_volume() {
        let v = super::listar().unwrap();
        for d in &v {
            println!("{} {}", if d.padrao { "*" } else { " " }, d.nome);
        }
        let atual = v.iter().find(|d| d.padrao).expect("sem saída padrão");
        super::definir(&atual.id).unwrap();
        assert!(super::listar().unwrap().iter().any(|d| d.padrao && d.id == atual.id));

        let vol = super::volume().unwrap();
        println!("volume {:.0}% mudo={}", vol.nivel * 100.0, vol.mudo);
        if !vol.mudo {
            super::definir_volume(vol.nivel).unwrap();
            assert!((super::volume().unwrap().nivel - vol.nivel).abs() < 0.01);
        }
    }
}
