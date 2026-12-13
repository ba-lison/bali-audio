// A cada 1,5 s: usa sozinha a saída marcada "ao conectar", aplica os perfis por
// programa e mantém a bandeja e o painel em dia quando algo muda fora do app.
use crate::{audio, bandeja, config, sistema, Estado};
use std::collections::HashSet;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

pub fn iniciar(app: AppHandle) {
    std::thread::spawn(move || {
        let mut ids_antes: Option<HashSet<String>> = None;
        let mut padrao_antes = String::new();
        let mut volume_antes = None;
        // Perfil ativo: (programa, saída para onde voltar quando ele fechar).
        let mut perfil: Option<(String, String)> = None;

        loop {
            std::thread::sleep(Duration::from_millis(1500));
            let Ok(lista) = audio::listar() else { continue };
            let c = app.state::<Estado>().config.lock().unwrap().clone();
            let padrao = lista.iter().find(|d| d.padrao).map(|d| d.id.clone()).unwrap_or_default();
            let mut trocou = false;

            // 1. Saída marcada "ao conectar" acabou de aparecer.
            let ids: HashSet<String> = lista.iter().map(|d| d.id.clone()).collect();
            if let Some(antes) = &ids_antes {
                for f in c.favoritos.iter().filter(|f| f.ao_conectar) {
                    if let Some(d) = config::acha(&lista, &f.procura) {
                        if !antes.contains(&d.id) && !d.padrao && audio::definir(&d.id).is_ok() {
                            trocou = true;
                        }
                    }
                }
            }
            ids_antes = Some(ids);

            // 2. Perfis por programa.
            if !c.perfis.is_empty() || perfil.is_some() {
                let abertos: HashSet<String> = sistema::programas().into_iter().collect();
                match &perfil {
                    Some((prog, volta)) if !abertos.contains(prog) => {
                        if lista.iter().any(|d| &d.id == volta) && audio::definir(volta).is_ok() {
                            trocou = true;
                        }
                        perfil = None;
                    }
                    None => {
                        let ativo = c.perfis.iter().find_map(|p| {
                            let prog = p.programa.trim().to_lowercase();
                            let d = config::acha(&lista, &p.procura)?;
                            abertos.contains(&prog).then_some((prog, d))
                        });
                        if let Some((prog, d)) = ativo {
                            if !d.padrao && audio::definir(&d.id).is_ok() {
                                trocou = true;
                            }
                            perfil = Some((prog, padrao.clone()));
                        }
                    }
                    _ => {}
                }
            }

            // 3. Avisa a bandeja e o painel.
            let padrao = if trocou {
                audio::listar().ok().and_then(|l| l.into_iter().find(|d| d.padrao)).map(|d| d.id).unwrap_or_default()
            } else {
                padrao
            };
            let volume = audio::volume().ok();
            if padrao != padrao_antes || volume != volume_antes {
                bandeja::atualizar(&app);
            }
            if trocou {
                let _ = app.emit_to("main", "trocou", ());
            } else if padrao != padrao_antes {
                let _ = app.emit_to("main", "mudou", ());
            }
            padrao_antes = padrao;
            volume_antes = volume;
        }
    });
}
