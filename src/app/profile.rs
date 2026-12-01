//! Game profile data structures, modular per-feature settings, state synchronization,
//! and portable profile import/export (file & shareable string).

use std::ffi::OsStr;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;

use serde::{Deserialize, Deserializer, Serialize};

use crate::resources::crosshair::GerenciadorMira;
use crate::resources::filters::{self, ModoDaltonismo};
use crate::resources::magnifying_glass::GerenciadorLupa;
use crate::resources::reader::reader::GerenciadorLeitor;
use crate::resources::view_comfort::GerenciadorConforto;

const PREFIXO_CODIGO_PERFIL: &str = "GHOST1:";
const FORMATO_PERFIL_EXPORTADO: &str = "GhostOverlayProfile";
const VERSAO_PERFIL_EXPORTADO: u32 = 1;

fn default_true() -> bool {
    true
}

fn default_um() -> f32 {
    1.0
}

fn default_intervalo_leitura() -> f32 {
    3.0
}

fn default_largura_mouse() -> f32 {
    350.0
}

fn default_altura_mouse() -> f32 {
    80.0
}

fn default_fator_zoom() -> f32 {
    3.0
}

fn default_tamanho_janela_lupa() -> f32 {
    300.0
}

fn default_idioma() -> String {
    "pt".to_string()
}

fn default_modo_daltonismo() -> ModoDaltonismo {
    ModoDaltonismo::Desativado
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum CardFuncao {
    AjustesImagem,
    FiltroDaltonismo,
    MiraAuxiliar,
    Lupa,
    LeitorFixo,
    LeitorMouse,
    ConfortoVisual,
}

impl CardFuncao {
    pub fn todos() -> &'static [CardFuncao] {
        &[
            CardFuncao::AjustesImagem,
            CardFuncao::FiltroDaltonismo,
            CardFuncao::MiraAuxiliar,
            CardFuncao::Lupa,
            CardFuncao::LeitorFixo,
            CardFuncao::LeitorMouse,
            CardFuncao::ConfortoVisual,
        ]
    }

    pub fn titulo(&self) -> &'static str {
        match self {
            Self::AjustesImagem => "Ajustes de Imagem",
            Self::FiltroDaltonismo => "Filtro de Daltonismo",
            Self::MiraAuxiliar => "Mira na Tela",
            Self::Lupa => "Lupa",
            Self::LeitorFixo => "Leitor Fixo",
            Self::LeitorMouse => "Leitor de Mouse",
            Self::ConfortoVisual => "Âncoras Visuais",
        }
    }
}

pub fn default_cards_ativos() -> Vec<CardFuncao> {
    CardFuncao::todos().to_vec()
}

/// Deserializes `cards_ativos` while silently ignoring removed/unknown card variants
/// (such as legacy `"LimitadorAudio"` entries in older `config.json` files).
fn deserialize_cards_ativos<'de, D>(deserializer: D) -> Result<Vec<CardFuncao>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw_items = Vec::<serde_json::Value>::deserialize(deserializer)?;
    let mut cards = Vec::with_capacity(raw_items.len());
    for item in raw_items {
        if let Ok(card) = serde_json::from_value::<CardFuncao>(item) {
            if !cards.contains(&card) {
                cards.push(card);
            }
        }
    }
    if cards.is_empty() {
        Ok(default_cards_ativos())
    } else {
        Ok(cards)
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub struct ConfigAjustesImagem {
    #[serde(default)]
    pub imagem_ativa: bool,
    #[serde(default)]
    pub brilho: f32,
    #[serde(default = "default_um")]
    pub contraste: f32,
    #[serde(default = "default_um")]
    pub saturacao: f32,
}

impl Default for ConfigAjustesImagem {
    fn default() -> Self {
        Self {
            imagem_ativa: false,
            brilho: 0.0,
            contraste: 1.0,
            saturacao: 1.0,
        }
    }
}

impl ConfigAjustesImagem {
    pub fn sanitizar(&mut self) {
        self.brilho = clamp_finite(self.brilho, -0.5, 0.5, 0.0);
        self.contraste = clamp_finite(self.contraste, 0.3, 2.0, 1.0);
        self.saturacao = clamp_finite(self.saturacao, 0.0, 3.0, 1.0);
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ConfigFiltroDaltonismo {
    #[serde(default)]
    pub filtro_ativo: bool,
    #[serde(default = "default_modo_daltonismo")]
    pub filtro_atual: ModoDaltonismo,
    #[serde(default = "default_um")]
    pub intensidade: f32,
}

impl Default for ConfigFiltroDaltonismo {
    fn default() -> Self {
        Self {
            filtro_ativo: false,
            filtro_atual: ModoDaltonismo::Desativado,
            intensidade: 1.0,
        }
    }
}

impl ConfigFiltroDaltonismo {
    pub fn sanitizar(&mut self) {
        self.intensidade = clamp_finite(self.intensidade, 0.0, 1.0, 1.0);
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct ConfigLeitorTela {
    #[serde(default)]
    pub leitor_fixo_ativo: bool,
    #[serde(default)]
    pub leitor_mouse_ativo: bool,
    #[serde(default = "default_um")]
    pub tts_volume: f32,
    #[serde(default = "default_um")]
    pub tts_velocidade: f32,
    #[serde(default = "default_um")]
    pub tts_pitch: f32,
    #[serde(default)]
    pub leitura_periodica: bool,
    #[serde(default = "default_intervalo_leitura")]
    pub intervalo_leitura: f32,
    #[serde(default = "default_largura_mouse")]
    pub largura_area_mouse: f32,
    #[serde(default = "default_altura_mouse")]
    pub altura_area_mouse: f32,
    #[serde(default)]
    pub offset_x_mouse: f32,
    #[serde(default)]
    pub offset_y_mouse: f32,
    #[serde(default)]
    pub traduzir: bool,
    #[serde(default = "default_idioma")]
    pub idioma_destino: String,
}

impl Default for ConfigLeitorTela {
    fn default() -> Self {
        Self {
            leitor_fixo_ativo: false,
            leitor_mouse_ativo: false,
            tts_volume: 1.0,
            tts_velocidade: 1.0,
            tts_pitch: 1.0,
            leitura_periodica: false,
            intervalo_leitura: 3.0,
            largura_area_mouse: 350.0,
            altura_area_mouse: 80.0,
            offset_x_mouse: 0.0,
            offset_y_mouse: 0.0,
            traduzir: false,
            idioma_destino: default_idioma(),
        }
    }
}

impl ConfigLeitorTela {
    pub fn from_leitor(leitor: &GerenciadorLeitor) -> Self {
        Self {
            leitor_fixo_ativo: leitor.ativo_fixo,
            leitor_mouse_ativo: leitor.ativo_mouse,
            tts_volume: leitor.tts_volume,
            tts_velocidade: leitor.tts_velocidade,
            tts_pitch: leitor.tts_pitch,
            leitura_periodica: leitor.leitura_periodica,
            intervalo_leitura: leitor.intervalo_leitura,
            largura_area_mouse: leitor.largura_area_mouse,
            altura_area_mouse: leitor.altura_area_mouse,
            offset_x_mouse: leitor.offset_x_mouse,
            offset_y_mouse: leitor.offset_y_mouse,
            traduzir: leitor.traduzir,
            idioma_destino: leitor.idioma_destino.clone(),
        }
    }

    pub fn aplicar_ao_leitor(
        &self,
        leitor: &mut GerenciadorLeitor,
        overlay_ativo: bool,
        has_fixed: bool,
        has_mouse: bool,
    ) {
        leitor.ativo_fixo = has_fixed && self.leitor_fixo_ativo;
        leitor.ativo_mouse = has_mouse && self.leitor_mouse_ativo;
        if !overlay_ativo || (!leitor.ativo_fixo && !leitor.ativo_mouse) {
            leitor.parar_leitura();
        }
        leitor.tts_volume = self.tts_volume;
        leitor.tts_velocidade = self.tts_velocidade;
        leitor.tts_pitch = self.tts_pitch;
        leitor.leitura_periodica = self.leitura_periodica;
        leitor.intervalo_leitura = self.intervalo_leitura;
        leitor.largura_area_mouse = self.largura_area_mouse;
        leitor.altura_area_mouse = self.altura_area_mouse;
        leitor.offset_x_mouse = self.offset_x_mouse;
        leitor.offset_y_mouse = self.offset_y_mouse;
        leitor.traduzir = self.traduzir;
        leitor.idioma_destino = self.idioma_destino.clone();
        leitor.atualizar_config_tts();
    }

    pub fn sanitizar(&mut self) {
        self.tts_volume = clamp_finite(self.tts_volume, 0.0, 1.0, 1.0);
        self.tts_velocidade = clamp_finite(self.tts_velocidade, 0.5, 2.0, 1.0);
        self.tts_pitch = clamp_finite(self.tts_pitch, 0.5, 2.0, 1.0);
        self.intervalo_leitura = clamp_finite(self.intervalo_leitura, 1.0, 15.0, 3.0);
        self.largura_area_mouse = clamp_finite(self.largura_area_mouse, 50.0, 1000.0, 350.0);
        self.altura_area_mouse = clamp_finite(self.altura_area_mouse, 30.0, 500.0, 80.0);
        self.offset_x_mouse = clamp_finite(self.offset_x_mouse, -500.0, 500.0, 0.0);
        self.offset_y_mouse = clamp_finite(self.offset_y_mouse, -500.0, 500.0, 0.0);

        if !matches!(self.idioma_destino.as_str(), "pt" | "en" | "es") {
            self.idioma_destino = default_idioma();
        }
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub struct ConfigLupa {
    #[serde(default)]
    pub lupa_ativa: bool,
    #[serde(default = "default_true")]
    pub lupa_modo_mouse: bool,
    #[serde(default = "default_fator_zoom")]
    pub lupa_fator_zoom: f32,
    #[serde(default = "default_tamanho_janela_lupa")]
    pub lupa_tamanho_janela: f32,
    #[serde(default)]
    pub lupa_pixel_art: bool,
}

impl Default for ConfigLupa {
    fn default() -> Self {
        Self {
            lupa_ativa: false,
            lupa_modo_mouse: true,
            lupa_fator_zoom: 3.0,
            lupa_tamanho_janela: 300.0,
            lupa_pixel_art: false,
        }
    }
}

impl ConfigLupa {
    pub fn from_lupa(lupa: &GerenciadorLupa) -> Self {
        Self {
            lupa_ativa: lupa.ativo,
            lupa_modo_mouse: lupa.modo_mouse,
            lupa_fator_zoom: lupa.fator_zoom,
            lupa_tamanho_janela: lupa.tamanho_janela,
            lupa_pixel_art: lupa.pixel_art,
        }
    }

    pub fn aplicar_a_lupa(&self, lupa: &mut GerenciadorLupa, has_magnifier: bool) {
        lupa.ativo = has_magnifier && self.lupa_ativa;
        lupa.modo_mouse = self.lupa_modo_mouse;
        lupa.fator_zoom = self.lupa_fator_zoom;
        lupa.tamanho_janela = self.lupa_tamanho_janela;
        lupa.pixel_art = self.lupa_pixel_art;
    }

    pub fn sanitizar(&mut self) {
        self.lupa_fator_zoom = clamp_finite(self.lupa_fator_zoom, 1.0, 10.0, 3.0);
        self.lupa_tamanho_janela = clamp_finite(self.lupa_tamanho_janela, 150.0, 800.0, 300.0);
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct PerfilJogo {
    pub nome: String,
    pub utilizado: bool,
    #[serde(
        default = "default_cards_ativos",
        deserialize_with = "deserialize_cards_ativos"
    )]
    pub cards_ativos: Vec<CardFuncao>,
    #[serde(flatten)]
    pub imagem: ConfigAjustesImagem,
    #[serde(flatten)]
    pub daltonismo: ConfigFiltroDaltonismo,
    #[serde(flatten)]
    pub leitor: ConfigLeitorTela,
    #[serde(flatten)]
    pub lupa: ConfigLupa,
    #[serde(default)]
    pub mira: GerenciadorMira,
    #[serde(default)]
    pub conforto: GerenciadorConforto,
}

#[derive(Clone, Serialize, Deserialize)]
struct PerfilExportado {
    formato: String,
    versao: u32,
    perfil: PerfilJogo,
}

impl PerfilJogo {
    pub fn novo_padrao(nome: String, utilizado: bool) -> Self {
        Self {
            nome,
            utilizado,
            cards_ativos: default_cards_ativos(),
            imagem: ConfigAjustesImagem::default(),
            daltonismo: ConfigFiltroDaltonismo::default(),
            leitor: ConfigLeitorTela::default(),
            lupa: ConfigLupa::default(),
            mira: GerenciadorMira::default(),
            conforto: GerenciadorConforto::default(),
        }
    }

    /// Synchronizes runtime managers whose live state lives outside `PerfilJogo`
    /// (`leitor`, `lupa`, `mira`, `conforto`) back into this profile.
    pub fn atualizar_com_subsistemas(
        &mut self,
        leitor: &GerenciadorLeitor,
        lupa: &GerenciadorLupa,
        mira: &GerenciadorMira,
        conforto: &GerenciadorConforto,
    ) {
        self.utilizado = true;
        self.leitor = ConfigLeitorTela::from_leitor(leitor);
        self.lupa = ConfigLupa::from_lupa(lupa);
        self.mira = mira.clone();
        self.conforto = conforto.clone();
    }

    /// Applies this profile's image and colorblindness parameters to the Windows
    /// display color matrix, respecting both the master switch and card toggles.
    pub fn aplicar_filtros_visuais(&self, overlay_ativo: bool) {
        if !overlay_ativo {
            filters::atualizar_filtros(ModoDaltonismo::Desativado, 0.0, 1.0, 1.0, 1.0);
            return;
        }

        let has_image = self.cards_ativos.contains(&CardFuncao::AjustesImagem);
        let has_filter = self.cards_ativos.contains(&CardFuncao::FiltroDaltonismo);

        let mode = if has_filter && self.daltonismo.filtro_ativo {
            self.daltonismo.filtro_atual
        } else {
            ModoDaltonismo::Desativado
        };

        let (brightness, contrast, saturation) = if has_image && self.imagem.imagem_ativa {
            (
                self.imagem.brilho,
                self.imagem.contraste,
                self.imagem.saturacao,
            )
        } else {
            (0.0, 1.0, 1.0)
        };

        filters::atualizar_filtros(
            mode,
            brightness,
            contrast,
            saturation,
            self.daltonismo.intensidade,
        );
    }

    pub fn aplicar_ao_sistema(
        &self,
        overlay_ativo: bool,
        leitor: &mut GerenciadorLeitor,
        lupa: &mut GerenciadorLupa,
        mira: &mut GerenciadorMira,
        conforto: &mut GerenciadorConforto,
    ) {
        let has_fixed_reader = self.cards_ativos.contains(&CardFuncao::LeitorFixo);
        let has_mouse_reader = self.cards_ativos.contains(&CardFuncao::LeitorMouse);
        let has_magnifier = self.cards_ativos.contains(&CardFuncao::Lupa);
        let has_crosshair = self.cards_ativos.contains(&CardFuncao::MiraAuxiliar);
        let has_comfort = self.cards_ativos.contains(&CardFuncao::ConfortoVisual);

        self.leitor
            .aplicar_ao_leitor(leitor, overlay_ativo, has_fixed_reader, has_mouse_reader);
        self.lupa.aplicar_a_lupa(lupa, has_magnifier);

        *mira = self.mira.clone();
        if !has_crosshair {
            mira.ativo = false;
        }

        *conforto = self.conforto.clone();
        if !has_comfort {
            conforto.ativo = false;
        }

        self.aplicar_filtros_visuais(overlay_ativo);
    }

    /// Serializes this profile into a formatted JSON document ready to save to a file.
    pub fn exportar_para_json(&self) -> Result<String, String> {
        let pacote = PerfilExportado {
            formato: FORMATO_PERFIL_EXPORTADO.to_string(),
            versao: VERSAO_PERFIL_EXPORTADO,
            perfil: self.clone(),
        };
        serde_json::to_string_pretty(&pacote)
            .map_err(|e| format!("Falha ao gerar JSON do perfil: {}", e))
    }

    /// Serializes this profile into a compact, single-line shareable string (`GHOST1:...`).
    pub fn exportar_para_codigo(&self) -> Result<String, String> {
        let pacote = PerfilExportado {
            formato: FORMATO_PERFIL_EXPORTADO.to_string(),
            versao: VERSAO_PERFIL_EXPORTADO,
            perfil: self.clone(),
        };
        let bytes = serde_json::to_vec(&pacote)
            .map_err(|e| format!("Falha ao serializar código do perfil: {}", e))?;
        Ok(format!("{}{}", PREFIXO_CODIGO_PERFIL, base64_encode(&bytes)))
    }

    /// Parses and validates a profile from either a `GHOST1:...` shareable code or raw JSON.
    pub fn importar_de_texto(entrada: &str) -> Result<Self, String> {
        let trimmed = entrada.trim();
        if trimmed.is_empty() {
            return Err("Cole um código de perfil ou escolha um arquivo.".to_string());
        }

        let json_str = if trimmed.len() >= PREFIXO_CODIGO_PERFIL.len()
            && trimmed[..PREFIXO_CODIGO_PERFIL.len()]
                .eq_ignore_ascii_case(PREFIXO_CODIGO_PERFIL)
        {
            let payload = &trimmed[PREFIXO_CODIGO_PERFIL.len()..];
            let decoded = base64_decode(payload)?;
            String::from_utf8(decoded)
                .map_err(|_| "Código de perfil corrompido (UTF-8 inválido).".to_string())?
        } else {
            trimmed.to_string()
        };

        let mut perfil = if let Ok(pacote) = serde_json::from_str::<PerfilExportado>(&json_str) {
            if pacote.formato != FORMATO_PERFIL_EXPORTADO {
                return Err("Formato de arquivo de perfil não reconhecido.".to_string());
            }
            pacote.perfil
        } else {
            serde_json::from_str::<PerfilJogo>(&json_str).map_err(|_| {
                "Não foi possível ler o perfil. Verifique o código ou arquivo.".to_string()
            })?
        };

        perfil.sanitizar();
        Ok(perfil)
    }

    pub fn sanitizar(&mut self) {
        if self.nome.trim().is_empty() {
            self.nome = "Perfil Importado".to_string();
        } else {
            self.nome = self.nome.trim().to_string();
        }
        self.utilizado = true;

        if self.cards_ativos.is_empty() {
            self.cards_ativos = default_cards_ativos();
        }

        self.imagem.sanitizar();
        self.daltonismo.sanitizar();
        self.leitor.sanitizar();
        self.lupa.sanitizar();
    }
}

fn clamp_finite(val: f32, min: f32, max: f32, fallback: f32) -> f32 {
    if val.is_finite() {
        val.clamp(min, max)
    } else {
        fallback
    }
}

const B64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(((input.len() + 2) / 3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;

        out.push(B64_ALPHABET[((n >> 18) & 0x3F) as usize] as char);
        out.push(B64_ALPHABET[((n >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_ALPHABET[((n >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_ALPHABET[(n & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    let cleaned: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if cleaned.is_empty() || cleaned.len() % 4 != 0 {
        return Err("Código de perfil inválido ou incompleto.".to_string());
    }

    let mut out = Vec::with_capacity((cleaned.len() / 4) * 3);
    let total_chunks = cleaned.len() / 4;

    for (chunk_idx, chunk) in cleaned.chunks_exact(4).enumerate() {
        let mut vals = [0u8; 4];
        let mut pad_count = 0;

        for (i, &ch) in chunk.iter().enumerate() {
            if ch == b'=' {
                if chunk_idx + 1 != total_chunks || i < 2 {
                    return Err("Código de perfil com preenchimento inválido.".to_string());
                }
                pad_count += 1;
                vals[i] = 0;
            } else if pad_count > 0 {
                return Err("Código de perfil inválido.".to_string());
            } else {
                vals[i] = match ch {
                    b'A'..=b'Z' => ch - b'A',
                    b'a'..=b'z' => ch - b'a' + 26,
                    b'0'..=b'9' => ch - b'0' + 52,
                    b'+' => 62,
                    b'/' => 63,
                    _ => return Err("Código de perfil contém caracteres inválidos.".to_string()),
                };
            }
        }

        let n = ((vals[0] as u32) << 18)
            | ((vals[1] as u32) << 12)
            | ((vals[2] as u32) << 6)
            | (vals[3] as u32);

        out.push(((n >> 16) & 0xFF) as u8);
        if pad_count < 2 {
            out.push(((n >> 8) & 0xFF) as u8);
        }
        if pad_count == 0 {
            out.push((n & 0xFF) as u8);
        }
    }

    Ok(out)
}

#[repr(C)]
struct OpenFileNameW {
    l_struct_size: u32,
    hwnd_owner: isize,
    h_instance: isize,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: isize,
    lp_template_name: *const u16,
    pv_reserved: *mut core::ffi::c_void,
    dw_reserved: u32,
    flags_ex: u32,
}

#[link(name = "comdlg32")]
unsafe extern "system" {
    fn GetSaveFileNameW(lpofn: *mut OpenFileNameW) -> i32;
    fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn OpenClipboard(hwnd_new_owner: isize) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn GetClipboardData(u_format: u32) -> *mut core::ffi::c_void;
    fn SetClipboardData(u_format: u32, h_mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> *mut core::ffi::c_void;
    fn GlobalFree(h_mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    fn GlobalLock(h_mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    fn GlobalUnlock(h_mem: *mut core::ffi::c_void) -> i32;
}

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "perfil_ghostoverlay".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Opens the native Windows Save File dialog to export a profile `.json` file.
pub fn selecionar_caminho_salvar_perfil(nome_sugerido: &str) -> Option<PathBuf> {
    let filter = to_wide_null("Perfil GhostOverlay (*.json)\0*.json\0Todos os arquivos (*.*)\0*.*\0");
    let title = to_wide_null("Exportar Perfil GhostOverlay");
    let def_ext = to_wide_null("json");

    let mut file_buf = vec![0u16; 1024];
    let default_name = format!("{}.json", sanitize_filename(nome_sugerido));
    for (dst, src) in file_buf
        .iter_mut()
        .zip(OsStr::new(&default_name).encode_wide())
    {
        *dst = src;
    }

    let mut ofn = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: 0,
        h_instance: 0,
        lpstr_filter: filter.as_ptr(),
        lpstr_custom_filter: std::ptr::null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: file_buf.len() as u32,
        lpstr_file_title: std::ptr::null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: std::ptr::null(),
        lpstr_title: title.as_ptr(),
        flags: 0x0000_0002 | 0x0000_0800 | 0x0000_0008, // OVERWRITEPROMPT | PATHMUSTEXIST | NOCHANGEDIR
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: def_ext.as_ptr(),
        l_cust_data: 0,
        lpfn_hook: 0,
        lp_template_name: std::ptr::null(),
        pv_reserved: std::ptr::null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };

    let ok = unsafe { GetSaveFileNameW(&mut ofn) };
    if ok == 0 {
        return None;
    }

    let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    let path = PathBuf::from(std::ffi::OsString::from_wide(&file_buf[..end]));
    if path.as_os_str().is_empty() {
        None
    } else {
        Some(path)
    }
}

/// Opens the native Windows Open File dialog to import a profile `.json` file.
pub fn selecionar_caminho_abrir_perfil() -> Option<PathBuf> {
    let filter = to_wide_null("Perfil GhostOverlay (*.json)\0*.json\0Todos os arquivos (*.*)\0*.*\0");
    let title = to_wide_null("Importar Perfil GhostOverlay");
    let mut file_buf = vec![0u16; 1024];

    let mut ofn = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: 0,
        h_instance: 0,
        lpstr_filter: filter.as_ptr(),
        lpstr_custom_filter: std::ptr::null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: file_buf.len() as u32,
        lpstr_file_title: std::ptr::null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: std::ptr::null(),
        lpstr_title: title.as_ptr(),
        flags: 0x0000_1000 | 0x0000_0800 | 0x0000_0008, // FILEMUSTEXIST | PATHMUSTEXIST | NOCHANGEDIR
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: std::ptr::null(),
        l_cust_data: 0,
        lpfn_hook: 0,
        lp_template_name: std::ptr::null(),
        pv_reserved: std::ptr::null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };

    let ok = unsafe { GetOpenFileNameW(&mut ofn) };
    if ok == 0 {
        return None;
    }

    let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    let path = PathBuf::from(std::ffi::OsString::from_wide(&file_buf[..end]));
    if path.as_os_str().is_empty() {
        None
    } else {
        Some(path)
    }
}

/// Reads plain UTF-16 text from the Windows clipboard (`CF_UNICODETEXT = 13`).
pub fn ler_texto_area_transferencia() -> Option<String> {
    unsafe {
        if OpenClipboard(0) == 0 {
            return None;
        }
        let result = (|| {
            let handle = GetClipboardData(13);
            if handle.is_null() {
                return None;
            }
            let ptr = GlobalLock(handle) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0usize;
            while *ptr.add(len) != 0 {
                len += 1;
                if len > 1_000_000 {
                    break;
                }
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let text = String::from_utf16_lossy(slice);
            GlobalUnlock(handle);
            Some(text)
        })();
        CloseClipboard();
        result
    }
}

/// Writes plain UTF-16 text to the Windows clipboard (`CF_UNICODETEXT = 13`).
pub fn escrever_texto_area_transferencia(texto: &str) -> bool {
    const CF_UNICODETEXT: u32 = 13;
    const GMEM_MOVEABLE: u32 = 0x0002;

    let utf16: Vec<u16> = texto.encode_utf16().chain(std::iter::once(0)).collect();
    let byte_len = utf16.len() * std::mem::size_of::<u16>();

    unsafe {
        if OpenClipboard(0) == 0 {
            return false;
        }

        if EmptyClipboard() == 0 {
            CloseClipboard();
            return false;
        }

        let h_mem = GlobalAlloc(GMEM_MOVEABLE, byte_len);
        if h_mem.is_null() {
            CloseClipboard();
            return false;
        }

        let dst = GlobalLock(h_mem) as *mut u16;
        if dst.is_null() {
            GlobalFree(h_mem);
            CloseClipboard();
            return false;
        }

        std::ptr::copy_nonoverlapping(utf16.as_ptr(), dst, utf16.len());
        GlobalUnlock(h_mem);

        if SetClipboardData(CF_UNICODETEXT, h_mem).is_null() {
            GlobalFree(h_mem);
            CloseClipboard();
            return false;
        }

        CloseClipboard();
        true
    }
}