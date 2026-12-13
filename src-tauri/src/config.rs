// Preferências: saídas favoritas (ordem, nome, ícone, uso automático), atalhos e perfis.
// Fica em %APPDATA%\dev.bali.audio\config.json.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize, Clone)]
pub struct Favorito {
    /// Trecho do nome que o Windows dá à saída.
    pub procura: String,
    pub nome: String,
    pub icone: String,
    /// Ao ser conectada, vira a saída padrão sozinha.
    #[serde(default)]
    pub ao_conectar: bool,
}

/// Enquanto o programa estiver aberto, o som vai para a saída indicada.
#[derive(Serialize, Deserialize, Clone)]
pub struct Perfil {
    pub programa: String,
    pub procura: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    pub atalho_painel: String,
    /// Vazio = sem atalho.
    #[serde(default)]
    pub atalho_trocar: String,
    pub favoritos: Vec<Favorito>,
    #[serde(default)]
    pub perfis: Vec<Perfil>,
    /// Apps que não aparecem no painel (pelo nome, sem diferenciar maiúsculas), ex.: ferramentas que
    /// tratam o áudio e ficam sempre com o som aberto.
    #[serde(default)]
    pub apps_ocultos: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        // Sem favoritos, o painel mostra todas as saídas até a pessoa escolher as suas.
        Config {
            atalho_painel: "ctrl+alt+KeyA".into(),
            atalho_trocar: "ctrl+alt+KeyS".into(),
            favoritos: vec![],
            perfis: vec![],
            apps_ocultos: vec![],
        }
    }
}

impl Config {
    /// O favorito que corresponde a este nome de saída do Windows.
    pub fn favorito(&self, nome: &str) -> Option<&Favorito> {
        let nome = nome.to_lowercase();
        self.favoritos.iter().find(|f| nome.contains(&f.procura.to_lowercase()))
    }
}

pub fn acha<'a>(lista: &'a [crate::audio::Dispositivo], procura: &str) -> Option<&'a crate::audio::Dispositivo> {
    let p = procura.to_lowercase();
    lista.iter().find(|d| d.nome.to_lowercase().contains(&p))
}

fn arquivo(app: &AppHandle) -> PathBuf {
    app.path().app_config_dir().expect("pasta de configuração").join("config.json")
}

pub fn ler(app: &AppHandle) -> Config {
    std::fs::read_to_string(arquivo(app))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn gravar(app: &AppHandle, c: &Config) -> std::io::Result<()> {
    let p = arquivo(app);
    std::fs::create_dir_all(p.parent().unwrap())?;
    std::fs::write(p, serde_json::to_string_pretty(c).unwrap())
}
