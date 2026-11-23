// src/app/profile.rs
use serde::{Deserialize, Serialize};
use crate::resources::audio::GerenciadorAudio;
use crate::system::config::AppConfig;
use crate::resources::crosshair::GerenciadorMira;
use crate::resources::filters::{self, ModoDaltonismo};
use crate::resources::reader::reader::GerenciadorLeitor;
use crate::resources::magnifying_glass::GerenciadorLupa;
use crate::resources::view_comfort::GerenciadorConforto;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum CardFuncao {
    AjustesImagem,
    FiltroDaltonismo,
    LimitadorAudio,
    MiraAuxiliar,
    Lupa,
    LeitorTela,
    ConfortoVisual,
}

impl CardFuncao {
    pub fn todos() -> &'static [CardFuncao] {
        &[
            CardFuncao::AjustesImagem,
            CardFuncao::FiltroDaltonismo,
            CardFuncao::LimitadorAudio,
            CardFuncao::MiraAuxiliar,
            CardFuncao::Lupa,
            CardFuncao::LeitorTela,
            CardFuncao::ConfortoVisual,
        ]
    }

    pub fn titulo(&self) -> &'static str {
        match self {
            Self::AjustesImagem => "Ajustes de Exibição Visual",
            Self::FiltroDaltonismo => "Filtros para Daltonismo",
            Self::LimitadorAudio => "Limitador de Pico Sonoro",
            Self::MiraAuxiliar => "Mira de Referência Central",
            Self::Lupa => "Ampliador de Tela",
            Self::LeitorTela => "Leitor de Tela (OCR e Voz)",
            Self::ConfortoVisual => "Redução de Cinetose",
        }
    }
}

pub fn default_cards_ativos() -> Vec<CardFuncao> {
    CardFuncao::todos().to_vec()
}

#[derive(Clone, Serialize, Deserialize)]
pub struct PerfilJogo {
    pub nome: String,
    pub utilizado: bool,
    #[serde(default = "default_cards_ativos")]
    pub cards_ativos: Vec<CardFuncao>,
    pub filtro_atual: ModoDaltonismo,
    pub brilho: f32,
    pub contraste: f32,
    pub saturacao: f32,
    pub intensidade: f32,
    pub limitador_ligado: bool,
    pub limite_volume: f32,
    pub leitor_ativo: bool,
    pub tts_volume: f32,
    pub tts_velocidade: f32,
    pub tts_pitch: f32,
    pub leitura_periodica: bool,
    pub intervalo_leitura: f32,
    pub leitura_mouse: bool,
    pub largura_area_mouse: f32,
    pub altura_area_mouse: f32,
    pub lupa_ativa: bool,
    pub lupa_modo_mouse: bool,
    pub lupa_fator_zoom: f32,
    pub lupa_tamanho_janela: f32,
    pub lupa_pixel_art: bool,
    #[serde(default)]
    pub mira: GerenciadorMira,
    #[serde(default)]
    pub conforto: GerenciadorConforto,
}

impl PerfilJogo {
    pub fn from_config(nome: String, utilizado: bool, c: &AppConfig) -> Self {
        Self {
            nome,
            utilizado,
            cards_ativos: default_cards_ativos(),
            filtro_atual: c.filtro_atual,
            brilho: c.brilho,
            contraste: c.contraste,
            saturacao: c.saturacao,
            intensidade: c.intensidade,
            limitador_ligado: c.limitador_ligado,
            limite_volume: c.limite_volume,
            leitor_ativo: c.leitor_ativo,
            tts_volume: c.tts_volume,
            tts_velocidade: c.tts_velocidade,
            tts_pitch: c.tts_pitch,
            leitura_periodica: c.leitura_periodica,
            intervalo_leitura: c.intervalo_leitura,
            leitura_mouse: c.leitura_mouse,
            largura_area_mouse: c.largura_area_mouse,
            altura_area_mouse: c.altura_area_mouse,
            lupa_ativa: c.lupa_ativa,
            lupa_modo_mouse: c.lupa_modo_mouse,
            lupa_fator_zoom: c.lupa_fator_zoom,
            lupa_tamanho_janela: c.lupa_tamanho_janela,
            lupa_pixel_art: c.lupa_pixel_art,
            mira: c.mira.clone(),
            conforto: c.conforto.clone(),
        }
    }

    pub fn atualizar_com_estado(
        &mut self,
        config: &AppConfig,
        leitor: &GerenciadorLeitor,
        lupa: &GerenciadorLupa,
        mira: &GerenciadorMira,
        conforto: &GerenciadorConforto,
    ) {
        self.utilizado = true;
        self.filtro_atual = config.filtro_atual;
        self.brilho = config.brilho;
        self.contraste = config.contraste;
        self.saturacao = config.saturacao;
        self.intensidade = config.intensidade;
        self.limitador_ligado = config.limitador_ligado;
        self.limite_volume = config.limite_volume;
        self.leitor_ativo = leitor.ativo;
        self.tts_volume = leitor.tts_volume;
        self.tts_velocidade = leitor.tts_velocidade;
        self.tts_pitch = leitor.tts_pitch;
        self.leitura_periodica = leitor.leitura_periodica;
        self.intervalo_leitura = leitor.intervalo_leitura;
        self.leitura_mouse = leitor.leitura_mouse;
        self.largura_area_mouse = leitor.largura_area_mouse;
        self.altura_area_mouse = leitor.altura_area_mouse;
        self.lupa_ativa = lupa.ativo;
        self.lupa_modo_mouse = lupa.modo_mouse;
        self.lupa_fator_zoom = lupa.fator_zoom;
        self.lupa_tamanho_janela = lupa.tamanho_janela;
        self.lupa_pixel_art = lupa.pixel_art;
        self.mira = mira.clone();
        self.conforto = conforto.clone();
    }

    pub fn aplicar_ao_sistema(
        &self,
        config: &mut AppConfig,
        audio: &mut GerenciadorAudio,
        leitor: &mut GerenciadorLeitor,
        lupa: &mut GerenciadorLupa,
        mira: &mut GerenciadorMira,
        conforto: &mut GerenciadorConforto,
    ) {
        let tem_imagem = self.cards_ativos.contains(&CardFuncao::AjustesImagem);
        let tem_filtro = self.cards_ativos.contains(&CardFuncao::FiltroDaltonismo);
        let tem_audio = self.cards_ativos.contains(&CardFuncao::LimitadorAudio);
        let tem_leitor = self.cards_ativos.contains(&CardFuncao::LeitorTela);
        let tem_lupa = self.cards_ativos.contains(&CardFuncao::Lupa);
        let tem_mira = self.cards_ativos.contains(&CardFuncao::MiraAuxiliar);
        let tem_conforto = self.cards_ativos.contains(&CardFuncao::ConfortoVisual);

        config.filtro_atual = if tem_filtro {
            self.filtro_atual
        } else {
            ModoDaltonismo::Desativado
        };
        config.brilho = if tem_imagem { self.brilho } else { 0.0 };
        config.contraste = if tem_imagem { self.contraste } else { 1.0 };
        config.saturacao = if tem_imagem { self.saturacao } else { 1.0 };
        config.intensidade = if tem_filtro { self.intensidade } else { 1.0 };

        config.limitador_ligado = tem_audio && self.limitador_ligado;
        config.limite_volume = self.limite_volume;

        audio.set_ativo(config.limitador_ligado);
        audio.set_limite(self.limite_volume);

        leitor.ativo = tem_leitor && self.leitor_ativo;
        leitor.tts_volume = self.tts_volume;
        leitor.tts_velocidade = self.tts_velocidade;
        leitor.tts_pitch = self.tts_pitch;
        leitor.leitura_periodica = self.leitura_periodica;
        leitor.intervalo_leitura = self.intervalo_leitura;
        leitor.leitura_mouse = self.leitura_mouse;
        leitor.largura_area_mouse = self.largura_area_mouse;
        leitor.altura_area_mouse = self.altura_area_mouse;
        leitor.atualizar_config_tts();

        lupa.ativo = tem_lupa && self.lupa_ativa;
        lupa.modo_mouse = self.lupa_modo_mouse;
        lupa.fator_zoom = self.lupa_fator_zoom;
        lupa.tamanho_janela = self.lupa_tamanho_janela;
        lupa.pixel_art = self.lupa_pixel_art;

        *mira = self.mira.clone();
        if !tem_mira {
            mira.ativo = false;
        }

        *conforto = self.conforto.clone();
        if !tem_conforto {
            conforto.ativo = false;
        }

        crate::resources::filters::atualizar_filtros(
            config.filtro_atual,
            config.brilho,
            config.contraste,
            config.saturacao,
            config.intensidade,
        );
    }
}