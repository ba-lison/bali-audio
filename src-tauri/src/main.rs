#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod bandeja;
mod config;
mod sistema;
mod vigia;

use config::Config;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewWindow, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

const LARGURA: f64 = 360.0;
const MARGEM: f64 = 12.0;

pub struct Estado {
    pub config: Mutex<Config>,
    /// Quando o painel sumiu por perder o foco. Evita que o clique no ícone da
    /// bandeja (que tira o foco) feche e reabra o painel no mesmo gesto.
    sumiu: Mutex<Instant>,
}

fn hwnd(j: &WebviewWindow) -> Option<sistema::Hwnd> {
    j.hwnd().ok().map(|h| h.0 as _)
}

fn esconder_janela(j: &WebviewWindow) {
    if let Some(h) = hwnd(j) {
        sistema::esconder(h);
    }
}

#[tauri::command]
async fn listar() -> Result<Vec<audio::Dispositivo>, String> {
    audio::listar().map_err(|e| e.to_string())
}

#[tauri::command]
async fn definir(app: AppHandle, id: String) -> Result<(), String> {
    audio::definir(&id).map_err(|e| e.to_string())?;
    bandeja::atualizar(&app);
    Ok(())
}

#[tauri::command]
async fn volume() -> Result<audio::Volume, String> {
    audio::volume().map_err(|e| e.to_string())
}

#[tauri::command]
async fn definir_volume(app: AppHandle, nivel: f32) -> Result<audio::Volume, String> {
    let v = audio::definir_volume(nivel).map_err(|e| e.to_string())?;
    bandeja::atualizar(&app);
    Ok(v)
}

#[tauri::command]
async fn alternar_mudo(app: AppHandle) -> Result<audio::Volume, String> {
    let v = audio::alternar_mudo().map_err(|e| e.to_string())?;
    bandeja::atualizar(&app);
    Ok(v)
}

#[tauri::command]
async fn apps() -> Vec<audio::App> {
    audio::apps().unwrap_or_default()
}

#[tauri::command]
async fn rotear(pid: u32, id: String) -> Result<(), String> {
    audio::rotear(pid, &id).map_err(|e| e.to_string())
}

#[tauri::command]
async fn programas() -> Vec<String> {
    sistema::programas()
}

#[tauri::command]
fn destaque() -> sistema::Destaque {
    sistema::destaque()
}

#[tauri::command]
fn config_ler(estado: tauri::State<Estado>) -> Config {
    estado.config.lock().unwrap().clone()
}

#[tauri::command]
fn config_salvar(app: AppHandle, config: Config) -> Result<(), String> {
    if let Err(e) = registrar(&app, &config) {
        let atual = app.state::<Estado>().config.lock().unwrap().clone();
        let _ = registrar(&app, &atual);
        return Err(e);
    }
    config::gravar(&app, &config).map_err(|e| e.to_string())?;
    *app.state::<Estado>().config.lock().unwrap() = config;
    bandeja::atualizar(&app);
    Ok(())
}

/// Solta os atalhos enquanto o usuário grava um novo (senão o Windows os engole).
#[tauri::command]
fn atalhos_pausar(app: AppHandle) {
    let _ = app.global_shortcut().unregister_all();
}

#[tauri::command]
fn atalhos_retomar(app: AppHandle) {
    retomar(&app);
}

fn retomar(app: &AppHandle) {
    let c = app.state::<Estado>().config.lock().unwrap().clone();
    let _ = registrar(app, &c);
}

/// Posiciona no canto da área útil, como o painel nativo. Sem foco, aparece
/// sem roubar a janela ativa (aviso de troca, até dentro de jogo).
#[tauri::command]
fn mostrar(janela: WebviewWindow, altura: f64, foco: bool) {
    let escala = janela.scale_factor().unwrap_or(1.0);
    let area = sistema::area_util();
    let (w, h, m) = (
        (LARGURA * escala).round() as i32,
        (altura * escala).round() as i32,
        (MARGEM * escala).round() as i32,
    );
    let _ = janela.set_size(PhysicalSize::new(w as u32, h as u32));
    let _ = janela.set_position(PhysicalPosition::new(area.right - w - m, area.bottom - h - m));
    if let Some(h) = hwnd(&janela) {
        sistema::mostrar(h, foco);
    }
}

#[tauri::command]
fn esconder(janela: WebviewWindow) {
    esconder_janela(&janela);
}

#[tauri::command]
fn configuracoes(janela: WebviewWindow) {
    let _ = std::process::Command::new("explorer.exe").arg("ms-settings:sound").spawn();
    esconder_janela(&janela);
}

fn registrar(app: &AppHandle, c: &Config) -> Result<(), String> {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    gs.on_shortcut(c.atalho_painel.as_str(), |app, _, ev| {
        if ev.state == ShortcutState::Pressed {
            alternar(app);
        }
    })
    .map_err(|e| format!("Atalho do painel: {e}"))?;
    if !c.atalho_trocar.is_empty() {
        gs.on_shortcut(c.atalho_trocar.as_str(), |app, _, ev| {
            if ev.state == ShortcutState::Pressed {
                trocar(app);
            }
        })
        .map_err(|e| format!("Atalho de trocar: {e}"))?;
    }
    Ok(())
}

pub fn alternar(app: &AppHandle) {
    let Some(janela) = app.get_webview_window("main") else { return };
    let Some(h) = hwnd(&janela) else { return };
    if sistema::visivel(h) {
        sistema::esconder(h);
        return;
    }
    if app.state::<Estado>().sumiu.lock().unwrap().elapsed() < Duration::from_millis(300) {
        return;
    }
    // A página atualiza a lista, mede a altura e chama `mostrar`.
    let _ = janela.emit("abrir", ());
}

/// Passa para a próxima saída favorita conectada, na ordem do painel.
fn trocar(app: &AppHandle) {
    let c = app.state::<Estado>().config.lock().unwrap().clone();
    let Ok(lista) = audio::listar() else { return };
    // Sem favoritos escolhidos, alterna entre todas as saídas.
    let favs: Vec<&audio::Dispositivo> = if c.favoritos.is_empty() {
        lista.iter().collect()
    } else {
        c.favoritos.iter().filter_map(|f| config::acha(&lista, &f.procura)).collect()
    };
    if favs.is_empty() {
        return;
    }
    let i = favs.iter().position(|d| d.padrao).map_or(0, |i| (i + 1) % favs.len());
    if audio::definir(&favs[i].id).is_ok() {
        bandeja::atualizar(app);
        let _ = app.emit_to("main", "trocou", ());
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            listar,
            definir,
            volume,
            definir_volume,
            alternar_mudo,
            apps,
            rotear,
            programas,
            destaque,
            config_ler,
            config_salvar,
            atalhos_pausar,
            atalhos_retomar,
            mostrar,
            esconder,
            configuracoes
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            app.manage(Estado {
                config: Mutex::new(config::ler(&handle)),
                sumiu: Mutex::new(Instant::now() - Duration::from_secs(1)),
            });
            retomar(&handle);

            let janela = app.get_webview_window("main").unwrap();
            let j = janela.clone();
            let h2 = handle.clone();
            janela.on_window_event(move |ev| {
                if let WindowEvent::Focused(false) = ev {
                    // Espera um instante: se o foco foi para uma janela do próprio painel
                    // (a lista de um menu suspenso), ele fica aberto.
                    let (j, h2) = (j.clone(), h2.clone());
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(80));
                        if hwnd(&j).is_some_and(sistema::foco_e_meu) {
                            return;
                        }
                        esconder_janela(&j);
                        *h2.state::<Estado>().sumiu.lock().unwrap() = Instant::now();
                        // Se saiu no meio de uma edição, os atalhos voltam.
                        retomar(&h2);
                    });
                }
            });

            bandeja::criar(app)?;
            vigia::iniciar(handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Bali.Audio");
}

#[cfg(test)]
mod testes {
    use std::str::FromStr;
    use tauri_plugin_global_shortcut::Shortcut;

    // Formato que a página grava (modificadores + KeyboardEvent.code).
    #[test]
    fn atalhos_gravados_pela_pagina_sao_aceitos() {
        for a in ["ctrl+alt+KeyA", "ctrl+alt+KeyS", "super+shift+Digit1", "alt+F5", "ctrl+shift+Numpad3"] {
            assert!(Shortcut::from_str(a).is_ok(), "{a}");
        }
    }

    #[test]
    fn programas_abertos_aparecem() {
        let p = crate::sistema::programas();
        assert!(p.iter().any(|n| n == "explorer.exe"), "{p:?}");
    }
}
