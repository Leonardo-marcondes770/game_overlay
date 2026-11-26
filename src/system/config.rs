//! Global application preferences and persistent profile list storage with atomic writes
//! and debounced auto-save state tracking.

use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::app::profile::{ default_cards_ativos, ConfigAjustesImagem, ConfigFiltroDaltonismo, ConfigLeitorTela, ConfigLupa, PerfilJogo, };
use crate::resources::crosshair::GerenciadorMira;
use crate::resources::filters::{self, ModoDaltonismo};
use crate::resources::view_comfort::GerenciadorConforto;
use crate::system::hotkeys::ConfigAtalhos;

fn default_true() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone)]
pub struct AppConfig {
    // Master overlay switch (enabled by default)
    #[serde(default = "default_true")]
    pub overlay_ativo: bool,

    // Built-in screen reader for the overlay's own UI
    #[serde(default)]
    pub leitor_overlay_ativo: bool,

    // Show draggable launcher button when the main window is minimized
    #[serde(default = "default_true")]
    pub mostrar_logo_flutuante: bool,

    // Saved per-game profiles and active profile index
    #[serde(default)]
    pub perfis_salvos: Vec<PerfilJogo>,
    #[serde(default)]
    pub perfil_ativo_indice: usize,

    // Transient dirty-tracking flags for debounced auto-save
    #[serde(skip)]
    pub dirty: bool,
    #[serde(skip)]
    pub last_dirty_at: Option<Instant>,

    #[serde(default)]
    pub atalhos: ConfigAtalhos,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            overlay_ativo: true,
            leitor_overlay_ativo: false,
            mostrar_logo_flutuante: true,
            atalhos: ConfigAtalhos::default(),
            perfis_salvos: Vec::new(),
            perfil_ativo_indice: 0,
            dirty: false,
            last_dirty_at: None,
        }
    }
}

#[derive(Deserialize)]
struct LegacyConfigCampos {
    #[serde(flatten)]
    imagem: ConfigAjustesImagem,
    #[serde(flatten)]
    daltonismo: ConfigFiltroDaltonismo,
    #[serde(flatten)]
    leitor: ConfigLeitorTela,
    #[serde(flatten)]
    lupa: ConfigLupa,
    #[serde(default)]
    mira: GerenciadorMira,
    #[serde(default)]
    conforto: GerenciadorConforto,
}

impl AppConfig {
    /// Marks configuration as modified so `GhostOverlayApp::atualizar_tick` persists it
    /// after a short debounce window.
    pub fn marcar_sujo(&mut self) {
        self.dirty = true;
        self.last_dirty_at = Some(Instant::now());
    }

    /// Applies active image and colorblindness settings of the active profile
    /// to the Windows color matrix.
    pub fn aplicar_filtros_visuais(&self) {
        if let Some(perfil) = self.perfis_salvos.get(self.perfil_ativo_indice) {
            perfil.aplicar_filtros_visuais(self.overlay_ativo);
        } else {
            filters::atualizar_filtros(ModoDaltonismo::Desativado, 0.0, 1.0, 1.0, 1.0);
        }
    }

    fn config_dir_path() -> PathBuf {
        let mut path =
            PathBuf::from(std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string()));
        path.push("GhostOverlay");
        let _ = fs::create_dir_all(&path);
        path
    }

    fn config_file_path() -> PathBuf {
        let mut path = Self::config_dir_path();
        path.push("config.json");
        path
    }

    fn config_temp_path() -> PathBuf {
        let mut path = Self::config_dir_path();
        path.push("config.json.tmp");
        path
    }

    pub fn carregar() -> Self {
        if let Ok(json) = fs::read_to_string(Self::config_file_path()) {
            if let Ok(mut config) = serde_json::from_str::<AppConfig>(&json) {
                if config.perfis_salvos.is_empty() {
                    if let Ok(legacy) = serde_json::from_str::<LegacyConfigCampos>(&json) {
                        let mut perfil_migrado = PerfilJogo {
                            nome: "Perfil 1".to_string(),
                            utilizado: true,
                            cards_ativos: default_cards_ativos(),
                            imagem: legacy.imagem,
                            daltonismo: legacy.daltonismo,
                            leitor: legacy.leitor,
                            lupa: legacy.lupa,
                            mira: legacy.mira,
                            conforto: legacy.conforto,
                        };
                        perfil_migrado.sanitizar();
                        config.perfis_salvos.push(perfil_migrado);
                        config.perfil_ativo_indice = 0;
                        config.marcar_sujo();
                    }
                } else {
                    for perfil in &mut config.perfis_salvos {
                        perfil.sanitizar();
                    }
                    config.perfil_ativo_indice = config
                        .perfil_ativo_indice
                        .min(config.perfis_salvos.len().saturating_sub(1));
                }
                return config;
            }
        }
        Self::default()
    }

    pub fn salvar(&mut self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let tmp_path = Self::config_temp_path();
            let final_path = Self::config_file_path();

            if fs::write(&tmp_path, &json).is_ok() {
                if fs::rename(&tmp_path, &final_path).is_err() {
                    let _ = fs::write(&final_path, &json);
                    let _ = fs::remove_file(&tmp_path);
                }
            } else {
                let _ = fs::write(&final_path, &json);
            }
        }
        self.dirty = false;
        self.last_dirty_at = None;
    }
}