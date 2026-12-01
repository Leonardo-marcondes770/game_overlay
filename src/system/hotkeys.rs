//! Configurable global keyboard shortcuts, live key-combination capture for egui,
//! and dynamic synchronization with `global_hotkey::GlobalHotKeyManager`.

use egui::{Context, Event, Key};
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyManager,
};
use serde::{Deserialize, Serialize};

pub const TOTAL_ACOES_ATALHO: usize = 12;

fn egui_key_to_code(key: Key) -> Option<Code> {
    match key {
        Key::F1 => Some(Code::F1),
        Key::F2 => Some(Code::F2),
        Key::F3 => Some(Code::F3),
        Key::F4 => Some(Code::F4),
        Key::F5 => Some(Code::F5),
        Key::F6 => Some(Code::F6),
        Key::F7 => Some(Code::F7),
        Key::F8 => Some(Code::F8),
        Key::F9 => Some(Code::F9),
        Key::F10 => Some(Code::F10),
        Key::F11 => Some(Code::F11),
        Key::F12 => Some(Code::F12),

        Key::A => Some(Code::KeyA),
        Key::B => Some(Code::KeyB),
        Key::C => Some(Code::KeyC),
        Key::D => Some(Code::KeyD),
        Key::E => Some(Code::KeyE),
        Key::F => Some(Code::KeyF),
        Key::G => Some(Code::KeyG),
        Key::H => Some(Code::KeyH),
        Key::I => Some(Code::KeyI),
        Key::J => Some(Code::KeyJ),
        Key::K => Some(Code::KeyK),
        Key::L => Some(Code::KeyL),
        Key::M => Some(Code::KeyM),
        Key::N => Some(Code::KeyN),
        Key::O => Some(Code::KeyO),
        Key::P => Some(Code::KeyP),
        Key::Q => Some(Code::KeyQ),
        Key::R => Some(Code::KeyR),
        Key::S => Some(Code::KeyS),
        Key::T => Some(Code::KeyT),
        Key::U => Some(Code::KeyU),
        Key::V => Some(Code::KeyV),
        Key::W => Some(Code::KeyW),
        Key::X => Some(Code::KeyX),
        Key::Y => Some(Code::KeyY),
        Key::Z => Some(Code::KeyZ),

        Key::Num0 => Some(Code::Digit0),
        Key::Num1 => Some(Code::Digit1),
        Key::Num2 => Some(Code::Digit2),
        Key::Num3 => Some(Code::Digit3),
        Key::Num4 => Some(Code::Digit4),
        Key::Num5 => Some(Code::Digit5),
        Key::Num6 => Some(Code::Digit6),
        Key::Num7 => Some(Code::Digit7),
        Key::Num8 => Some(Code::Digit8),
        Key::Num9 => Some(Code::Digit9),

        Key::Insert => Some(Code::Insert),
        Key::Delete => Some(Code::Delete),
        Key::Home => Some(Code::Home),
        Key::End => Some(Code::End),
        Key::PageUp => Some(Code::PageUp),
        Key::PageDown => Some(Code::PageDown),

        Key::Space => Some(Code::Space),
        Key::ArrowUp => Some(Code::ArrowUp),
        Key::ArrowDown => Some(Code::ArrowDown),
        Key::ArrowLeft => Some(Code::ArrowLeft),
        Key::ArrowRight => Some(Code::ArrowRight),

        _ => None,
    }
}

fn nome_tecla(key: Key) -> &'static str {
    match key {
        Key::Space => "Espaço",
        Key::ArrowUp => "Seta Cima",
        Key::ArrowDown => "Seta Baixo",
        Key::ArrowLeft => "Seta Esquerda",
        Key::ArrowRight => "Seta Direita",
        _ => key.name(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AcaoAtalho {
    AbrirFecharOverlay,
    DesativarOverlay,
    PerfilAnterior,
    ProximoPerfil,
    AlternarLeitorInterface,
    AlternarAjustesImagem,
    AlternarFiltroDaltonismo,
    AlternarMiraAuxiliar,
    AlternarLupa,
    AlternarLeitorFixo,
    AlternarLeitorMouse,
    AlternarConfortoVisual,
}

impl AcaoAtalho {
    pub const TODAS: [AcaoAtalho; TOTAL_ACOES_ATALHO] = [
        AcaoAtalho::AbrirFecharOverlay,
        AcaoAtalho::DesativarOverlay,
        AcaoAtalho::PerfilAnterior,
        AcaoAtalho::ProximoPerfil,
        AcaoAtalho::AlternarLeitorInterface,
        AcaoAtalho::AlternarAjustesImagem,
        AcaoAtalho::AlternarFiltroDaltonismo,
        AcaoAtalho::AlternarMiraAuxiliar,
        AcaoAtalho::AlternarLupa,
        AcaoAtalho::AlternarLeitorFixo,
        AcaoAtalho::AlternarLeitorMouse,
        AcaoAtalho::AlternarConfortoVisual,
    ];

    pub fn indice(self) -> usize {
        match self {
            Self::AbrirFecharOverlay => 0,
            Self::DesativarOverlay => 1,
            Self::PerfilAnterior => 2,
            Self::ProximoPerfil => 3,
            Self::AlternarLeitorInterface => 4,
            Self::AlternarAjustesImagem => 5,
            Self::AlternarFiltroDaltonismo => 6,
            Self::AlternarMiraAuxiliar => 7,
            Self::AlternarLupa => 8,
            Self::AlternarLeitorFixo => 9,
            Self::AlternarLeitorMouse => 10,
            Self::AlternarConfortoVisual => 11,
        }
    }

    pub fn titulo(self) -> &'static str {
        match self {
            Self::AbrirFecharOverlay => "Abrir / fechar overlay",
            Self::DesativarOverlay => "Ativar / desativar overlay",
            Self::PerfilAnterior => "Perfil anterior (Subir)",
            Self::ProximoPerfil => "Próximo perfil (Descer)",
            Self::AlternarLeitorInterface => "Ativar / desativar leitor da interface",
            Self::AlternarAjustesImagem => "Módulo: Ajustes de Imagem",
            Self::AlternarFiltroDaltonismo => "Módulo: Filtro de Daltonismo",
            Self::AlternarMiraAuxiliar => "Módulo: Mira na Tela",
            Self::AlternarLupa => "Módulo: Lupa",
            Self::AlternarLeitorFixo => "Módulo: Leitor Fixo",
            Self::AlternarLeitorMouse => "Módulo: Leitor de Mouse",
            Self::AlternarConfortoVisual => "Módulo: Âncoras Visuais",
        }
    }

    pub fn descricao(self) -> &'static str {
        match self {
            Self::AbrirFecharOverlay => "Mostra ou minimiza o painel do GhostOverlay sobre o jogo.",
            Self::DesativarOverlay => "Liga ou pausa todos os módulos ativos sem fechar o aplicativo.",
            Self::PerfilAnterior => "Volta para o perfil anterior na lista de perfis salvos.",
            Self::ProximoPerfil => "Avança para o próximo perfil na lista de perfis salvos.",
            Self::AlternarLeitorInterface => {
                "Ativa ou desativa a narração por voz dos controles e botões da interface."
            }
            Self::AlternarAjustesImagem => {
                "Liga ou desliga os ajustes de brilho, contraste e saturação do perfil atual."
            }
            Self::AlternarFiltroDaltonismo => {
                "Liga ou desliga o filtro de daltonismo configurado no perfil atual."
            }
            Self::AlternarMiraAuxiliar => "Liga ou desliga a mira auxiliar na tela.",
            Self::AlternarLupa => "Liga ou desliga a lupa de ampliação.",
            Self::AlternarLeitorFixo => "Liga ou desliga a leitura OCR da região fixa.",
            Self::AlternarLeitorMouse => "Liga ou desliga a leitura OCR ao parar o cursor.",
            Self::AlternarConfortoVisual => {
                "Liga ou desliga as âncoras visuais e a vinheta para redução de cinetose."
            }
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct AtalhoTeclado {
    pub habilitado: bool,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub tecla: Key,
}

impl AtalhoTeclado {
    pub fn mesma_combinacao(&self, outro: &Self) -> bool {
        self.ctrl == outro.ctrl
            && self.shift == outro.shift
            && self.alt == outro.alt
            && self.tecla == outro.tecla
    }

    fn formatar(&self, separador: &str) -> String {
        let mut partes = Vec::with_capacity(4);
        if self.ctrl {
            partes.push("Ctrl");
        }
        if self.shift {
            partes.push("Shift");
        }
        if self.alt {
            partes.push("Alt");
        }
        partes.push(nome_tecla(self.tecla));
        partes.join(separador)
    }

    pub fn descricao(&self) -> String {
        if self.habilitado {
            self.formatar(" + ")
        } else {
            "Desativado".to_string()
        }
    }

    pub fn descricao_combinacao(&self) -> String {
        self.formatar(" + ")
    }

    pub fn descricao_falada(&self) -> String {
        if self.habilitado {
            self.formatar(" mais ")
        } else {
            "Desativado".to_string()
        }
    }

    pub fn to_global_hotkey(&self) -> Option<HotKey> {
        if !self.habilitado {
            return None;
        }
        let code = egui_key_to_code(self.tecla)?;
        let mut mods = Modifiers::empty();
        if self.ctrl {
            mods |= Modifiers::CONTROL;
        }
        if self.shift {
            mods |= Modifiers::SHIFT;
        }
        if self.alt {
            mods |= Modifiers::ALT;
        }
        Some(HotKey::new((!mods.is_empty()).then_some(mods), code))
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct ConfigAtalhos {
    #[serde(default = "default_atalho_abrir_fechar")]
    pub abrir_fechar_overlay: AtalhoTeclado,
    #[serde(default = "default_atalho_desativar")]
    pub desativar_overlay: AtalhoTeclado,
    #[serde(default = "default_atalho_perfil_anterior")]
    pub perfil_anterior: AtalhoTeclado,
    #[serde(default = "default_atalho_proximo_perfil", alias = "trocar_perfil")]
    pub proximo_perfil: AtalhoTeclado,
    #[serde(default = "default_atalho_leitor_interface")]
    pub leitor_interface: AtalhoTeclado,
    #[serde(default = "default_atalho_ajustes_imagem")]
    pub modulo_ajustes_imagem: AtalhoTeclado,
    #[serde(default = "default_atalho_filtro_daltonismo")]
    pub modulo_filtro_daltonismo: AtalhoTeclado,
    #[serde(default = "default_atalho_mira_auxiliar")]
    pub modulo_mira_auxiliar: AtalhoTeclado,
    #[serde(default = "default_atalho_lupa")]
    pub modulo_lupa: AtalhoTeclado,
    #[serde(default = "default_atalho_leitor_fixo")]
    pub modulo_leitor_fixo: AtalhoTeclado,
    #[serde(default = "default_atalho_leitor_mouse")]
    pub modulo_leitor_mouse: AtalhoTeclado,
    #[serde(default = "default_atalho_conforto_visual")]
    pub modulo_conforto_visual: AtalhoTeclado,
}

pub fn default_atalho_abrir_fechar() -> AtalhoTeclado {
    AtalhoTeclado {
        habilitado: true,
        ctrl: false,
        shift: true,
        alt: false,
        tecla: Key::F11,
    }
}

pub fn default_atalho_desativar() -> AtalhoTeclado {
    AtalhoTeclado {
        habilitado: true,
        ctrl: true,
        shift: false,
        alt: false,
        tecla: Key::M,
    }
}

pub fn default_atalho_perfil_anterior() -> AtalhoTeclado {
    AtalhoTeclado {
        habilitado: true,
        ctrl: false,
        shift: true,
        alt: false,
        tecla: Key::F9,
    }
}

pub fn default_atalho_proximo_perfil() -> AtalhoTeclado {
    AtalhoTeclado {
        habilitado: true,
        ctrl: false,
        shift: true,
        alt: false,
        tecla: Key::F10,
    }
}

pub fn default_atalho_leitor_interface() -> AtalhoTeclado {
    AtalhoTeclado {
        habilitado: true,
        ctrl: true,
        shift: false,
        alt: false,
        tecla: Key::L,
    }
}

fn default_atalho_modulo_desativado(tecla: Key) -> AtalhoTeclado {
    AtalhoTeclado {
        habilitado: false,
        ctrl: true,
        shift: false,
        alt: true,
        tecla,
    }
}

pub fn default_atalho_ajustes_imagem() -> AtalhoTeclado {
    default_atalho_modulo_desativado(Key::Num1)
}

pub fn default_atalho_filtro_daltonismo() -> AtalhoTeclado {
    default_atalho_modulo_desativado(Key::Num2)
}

pub fn default_atalho_mira_auxiliar() -> AtalhoTeclado {
    default_atalho_modulo_desativado(Key::Num3)
}

pub fn default_atalho_lupa() -> AtalhoTeclado {
    default_atalho_modulo_desativado(Key::Num4)
}

pub fn default_atalho_leitor_fixo() -> AtalhoTeclado {
    default_atalho_modulo_desativado(Key::Num5)
}

pub fn default_atalho_leitor_mouse() -> AtalhoTeclado {
    default_atalho_modulo_desativado(Key::Num6)
}

pub fn default_atalho_conforto_visual() -> AtalhoTeclado {
    default_atalho_modulo_desativado(Key::Num7)
}

impl Default for ConfigAtalhos {
    fn default() -> Self {
        Self {
            abrir_fechar_overlay: default_atalho_abrir_fechar(),
            desativar_overlay: default_atalho_desativar(),
            perfil_anterior: default_atalho_perfil_anterior(),
            proximo_perfil: default_atalho_proximo_perfil(),
            leitor_interface: default_atalho_leitor_interface(),
            modulo_ajustes_imagem: default_atalho_ajustes_imagem(),
            modulo_filtro_daltonismo: default_atalho_filtro_daltonismo(),
            modulo_mira_auxiliar: default_atalho_mira_auxiliar(),
            modulo_lupa: default_atalho_lupa(),
            modulo_leitor_fixo: default_atalho_leitor_fixo(),
            modulo_leitor_mouse: default_atalho_leitor_mouse(),
            modulo_conforto_visual: default_atalho_conforto_visual(),
        }
    }
}

impl ConfigAtalhos {
    pub fn obter(&self, acao: AcaoAtalho) -> &AtalhoTeclado {
        match acao {
            AcaoAtalho::AbrirFecharOverlay => &self.abrir_fechar_overlay,
            AcaoAtalho::DesativarOverlay => &self.desativar_overlay,
            AcaoAtalho::PerfilAnterior => &self.perfil_anterior,
            AcaoAtalho::ProximoPerfil => &self.proximo_perfil,
            AcaoAtalho::AlternarLeitorInterface => &self.leitor_interface,
            AcaoAtalho::AlternarAjustesImagem => &self.modulo_ajustes_imagem,
            AcaoAtalho::AlternarFiltroDaltonismo => &self.modulo_filtro_daltonismo,
            AcaoAtalho::AlternarMiraAuxiliar => &self.modulo_mira_auxiliar,
            AcaoAtalho::AlternarLupa => &self.modulo_lupa,
            AcaoAtalho::AlternarLeitorFixo => &self.modulo_leitor_fixo,
            AcaoAtalho::AlternarLeitorMouse => &self.modulo_leitor_mouse,
            AcaoAtalho::AlternarConfortoVisual => &self.modulo_conforto_visual,
        }
    }

    pub fn obter_mut(&mut self, acao: AcaoAtalho) -> &mut AtalhoTeclado {
        match acao {
            AcaoAtalho::AbrirFecharOverlay => &mut self.abrir_fechar_overlay,
            AcaoAtalho::DesativarOverlay => &mut self.desativar_overlay,
            AcaoAtalho::PerfilAnterior => &mut self.perfil_anterior,
            AcaoAtalho::ProximoPerfil => &mut self.proximo_perfil,
            AcaoAtalho::AlternarLeitorInterface => &mut self.leitor_interface,
            AcaoAtalho::AlternarAjustesImagem => &mut self.modulo_ajustes_imagem,
            AcaoAtalho::AlternarFiltroDaltonismo => &mut self.modulo_filtro_daltonismo,
            AcaoAtalho::AlternarMiraAuxiliar => &mut self.modulo_mira_auxiliar,
            AcaoAtalho::AlternarLupa => &mut self.modulo_lupa,
            AcaoAtalho::AlternarLeitorFixo => &mut self.modulo_leitor_fixo,
            AcaoAtalho::AlternarLeitorMouse => &mut self.modulo_leitor_mouse,
            AcaoAtalho::AlternarConfortoVisual => &mut self.modulo_conforto_visual,
        }
    }

    pub fn restaurar_acao(&mut self, acao: AcaoAtalho) {
        *self.obter_mut(acao) = match acao {
            AcaoAtalho::AbrirFecharOverlay => default_atalho_abrir_fechar(),
            AcaoAtalho::DesativarOverlay => default_atalho_desativar(),
            AcaoAtalho::PerfilAnterior => default_atalho_perfil_anterior(),
            AcaoAtalho::ProximoPerfil => default_atalho_proximo_perfil(),
            AcaoAtalho::AlternarLeitorInterface => default_atalho_leitor_interface(),
            AcaoAtalho::AlternarAjustesImagem => default_atalho_ajustes_imagem(),
            AcaoAtalho::AlternarFiltroDaltonismo => default_atalho_filtro_daltonismo(),
            AcaoAtalho::AlternarMiraAuxiliar => default_atalho_mira_auxiliar(),
            AcaoAtalho::AlternarLupa => default_atalho_lupa(),
            AcaoAtalho::AlternarLeitorFixo => default_atalho_leitor_fixo(),
            AcaoAtalho::AlternarLeitorMouse => default_atalho_leitor_mouse(),
            AcaoAtalho::AlternarConfortoVisual => default_atalho_conforto_visual(),
        };
    }

    pub fn conflito_com(&self, acao: AcaoAtalho) -> Option<AcaoAtalho> {
        let atual = self.obter(acao);
        if !atual.habilitado {
            return None;
        }
        AcaoAtalho::TODAS.into_iter().find(|&outra| {
            outra != acao && {
                let candidato = self.obter(outra);
                candidato.habilitado && atual.mesma_combinacao(candidato)
            }
        })
    }
}

pub enum ResultadoCapturaAtalho {
    Cancelado,
    Capturado(AtalhoTeclado),
}

pub fn capturar_combinacao_egui(ctx: &Context) -> Option<ResultadoCapturaAtalho> {
    ctx.input(|i| {
        if i.key_pressed(Key::Escape) {
            return Some(ResultadoCapturaAtalho::Cancelado);
        }

        for event in &i.events {
            if let Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } = event
            {
                if egui_key_to_code(*key).is_some() {
                    return Some(ResultadoCapturaAtalho::Capturado(AtalhoTeclado {
                        habilitado: true,
                        ctrl: modifiers.ctrl,
                        shift: modifiers.shift,
                        alt: modifiers.alt,
                        tecla: *key,
                    }));
                }
            }
        }

        None
    })
}

pub struct GerenciadorHotkeysGlobais {
    manager: GlobalHotKeyManager,
    config_aplicada: Option<ConfigAtalhos>,
    registrados: [Option<HotKey>; TOTAL_ACOES_ATALHO],
}

impl GerenciadorHotkeysGlobais {
    pub fn new() -> Self {
        let manager = GlobalHotKeyManager::new()
            .expect("Falha ao inicializar gerenciador de atalhos globais");
        Self {
            manager,
            config_aplicada: None,
            registrados: std::array::from_fn(|_| None),
        }
    }

    pub fn desregistrar_todos(&mut self) {
        for slot in &mut self.registrados {
            if let Some(hk) = slot.take() {
                let _ = self.manager.unregister(hk);
            }
        }
        self.config_aplicada = None;
    }

    pub fn sincronizar(
        &mut self,
        config: &ConfigAtalhos,
        pausado_para_captura: bool,
    ) -> [Option<String>; TOTAL_ACOES_ATALHO] {
        let mut erros = std::array::from_fn(|_| None);

        if pausado_para_captura {
            if self.config_aplicada.is_some() {
                self.desregistrar_todos();
            }
            return erros;
        }

        if self.config_aplicada.as_ref() == Some(config) {
            return erros;
        }

        self.desregistrar_todos();

        for acao in AcaoAtalho::TODAS {
            let idx = acao.indice();
            if let Some(conflito) = config.conflito_com(acao) {
                erros[idx] = Some(format!("Conflita com \"{}\".", conflito.titulo()));
                continue;
            }

            let atalho = config.obter(acao);
            if let Some(hk) = atalho.to_global_hotkey() {
                match self.manager.register(hk) {
                    Ok(()) => self.registrados[idx] = Some(hk),
                    Err(_) => {
                        erros[idx] = Some(format!(
                            "O atalho {} já está em uso por outro programa.",
                            atalho.descricao_combinacao()
                        ));
                    }
                }
            }
        }

        self.config_aplicada = Some(config.clone());
        erros
    }

    pub fn identificar_evento(&self, event_id: u32) -> Option<AcaoAtalho> {
        AcaoAtalho::TODAS.into_iter().find(|&acao| {
            self.registrados[acao.indice()]
                .is_some_and(|hk| hk.id() == event_id)
        })
    }
}