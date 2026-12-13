// Ícone da bandeja: mostra a saída ativa, abre o painel no clique, muda o volume
// na rolagem do mouse e deixa mudo no botão do meio.
use crate::{audio, sistema, Estado};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Mutex, OnceLock};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Rect};

const ID: &str = "bandeja";

macro_rules! png {
    ($t:literal) => {
        (
            include_bytes!(concat!("../icons/bandeja/", $t, "-branco.png")).as_slice(),
            include_bytes!(concat!("../icons/bandeja/", $t, "-preto.png")).as_slice(),
        )
    };
}

fn imagem(tipo: &str) -> Image<'static> {
    let (branco, preto) = match tipo {
        "fone" => png!("fone"),
        "headset" => png!("headset"),
        "tv" => png!("tv"),
        "alexa" => png!("alexa"),
        _ => png!("alto-falante"),
    };
    Image::from_bytes(if sistema::barra_clara() { preto } else { branco }).unwrap()
}

/// Ícone e dica da bandeja conforme a saída e o volume atuais.
pub fn atualizar(app: &AppHandle) {
    let Some(t) = app.tray_by_id(ID) else { return };
    let c = app.state::<Estado>().config.lock().unwrap().clone();
    let lista = audio::listar().unwrap_or_default();
    let atual = lista.iter().find(|d| d.padrao);
    let fav = atual.and_then(|d| c.favorito(&d.nome));
    let nome = fav
        .map(|f| f.nome.clone())
        .or_else(|| atual.map(|d| d.nome.clone()))
        .unwrap_or_else(|| "Nenhuma saída".into());
    let dica = match audio::volume() {
        Ok(v) if v.mudo => format!("{nome}: sem som"),
        Ok(v) => format!("{nome}: {:.0}%", v.nivel * 100.0),
        Err(_) => nome,
    };
    let _ = t.set_icon(Some(imagem(fav.map_or("alto-falante", |f| f.icone.as_str()))));
    let _ = t.set_tooltip(Some(dica));
}

fn mudo(app: &AppHandle) {
    let _ = audio::alternar_mudo();
    atualizar(app);
    let _ = app.emit_to("main", "volume", ());
}

// Rolagem sobre o ícone: a bandeja do Windows não avisa, então um gancho de mouse
// de baixo nível confere se o cursor está dentro do retângulo do ícone.
static SOBRE: AtomicBool = AtomicBool::new(false);
static RETANGULO: Mutex<(i32, i32, i32, i32)> = Mutex::new((0, 0, 0, 0));
static ROLAGEM: OnceLock<mpsc::Sender<i16>> = OnceLock::new();

fn guardar(r: &Rect) {
    let p = r.position.to_physical::<i32>(1.0);
    let s = r.size.to_physical::<i32>(1.0);
    *RETANGULO.lock().unwrap() = (p.x, p.y, p.x + s.width, p.y + s.height);
    SOBRE.store(true, Ordering::Relaxed);
}

fn gancho() {
    use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::*;

    unsafe extern "system" fn proc(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
        if code >= 0 && w.0 as u32 == WM_MOUSEWHEEL && SOBRE.load(Ordering::Relaxed) {
            let info = &*(l.0 as *const MSLLHOOKSTRUCT);
            let (x0, y0, x1, y1) = *RETANGULO.lock().unwrap();
            if (x0..x1).contains(&info.pt.x) && (y0..y1).contains(&info.pt.y) {
                if let Some(tx) = ROLAGEM.get() {
                    let _ = tx.send((info.mouseData >> 16) as u16 as i16);
                }
                return LRESULT(1);
            }
        }
        CallNextHookEx(None, code, w, l)
    }

    unsafe {
        let modulo = GetModuleHandleW(None).ok().map(|m| m.into());
        if SetWindowsHookExW(WH_MOUSE_LL, Some(proc), modulo, 0).is_err() {
            return;
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {}
    }
}

pub fn criar(app: &tauri::App) -> tauri::Result<()> {
    let mudo_item = MenuItem::with_id(app, "mudo", "Ativar ou desativar o som", true, None::<&str>)?;
    let sair = MenuItem::with_id(app, "sair", "Sair", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&mudo_item, &PredefinedMenuItem::separator(app)?, &sair])?;

    TrayIconBuilder::with_id(ID)
        .icon(imagem("alto-falante"))
        .tooltip("Saída de som")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, ev| match ev.id.as_ref() {
            "sair" => app.exit(0),
            "mudo" => mudo(app),
            _ => {}
        })
        .on_tray_icon_event(|t, ev| match ev {
            TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } => {
                crate::alternar(t.app_handle())
            }
            TrayIconEvent::Click { button: MouseButton::Middle, button_state: MouseButtonState::Up, .. } => {
                mudo(t.app_handle())
            }
            TrayIconEvent::Enter { rect, .. } | TrayIconEvent::Move { rect, .. } => guardar(&rect),
            TrayIconEvent::Leave { .. } => SOBRE.store(false, Ordering::Relaxed),
            _ => {}
        })
        .build(app)?;

    // Cada "clique" da roda vale 2%, como o volume do Windows.
    let (tx, rx) = mpsc::channel::<i16>();
    let _ = ROLAGEM.set(tx);
    let h = app.handle().clone();
    std::thread::spawn(move || {
        while let Ok(primeiro) = rx.recv() {
            let total: i32 = primeiro as i32 + rx.try_iter().map(|d| d as i32).sum::<i32>();
            if let Ok(v) = audio::volume() {
                let _ = audio::definir_volume(v.nivel + total as f32 / 120.0 * 0.02);
            }
            atualizar(&h);
            let _ = h.emit_to("main", "volume", ());
        }
    });
    std::thread::spawn(gancho);
    atualizar(app.handle());
    Ok(())
}
