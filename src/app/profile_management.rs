//! Profile switching, module toggling (individual and master switch), and card ordering.

use crate::app::{profile, CardFuncao, GhostOverlayApp, PerfilJogo};

impl GhostOverlayApp {
    /// Returns whether a given module card has its individual switch turned on.
    pub(crate) fn is_module_active(&self, card: CardFuncao) -> bool {
        let perfil = &self.perfis[self.perfil_atual];
        match card {
            CardFuncao::AjustesImagem => perfil.imagem.imagem_ativa,
            CardFuncao::FiltroDaltonismo => perfil.daltonismo.filtro_ativo,
            CardFuncao::MiraAuxiliar => self.mira.ativo,
            CardFuncao::Lupa => self.lupa.ativo,
            CardFuncao::LeitorFixo => self.leitor.ativo_fixo,
            CardFuncao::LeitorMouse => self.leitor.ativo_mouse,
            CardFuncao::ConfortoVisual => self.conforto.ativo,
        }
    }

    /// Sets the active flag of a single module without altering its internal parameters.
    fn set_module_active(&mut self, card: CardFuncao, active: bool) {
        match card {
            CardFuncao::AjustesImagem => {
                self.perfis[self.perfil_atual].imagem.imagem_ativa = active;
                self.aplicar_filtros_visuais();
            }
            CardFuncao::FiltroDaltonismo => {
                self.perfis[self.perfil_atual].daltonismo.filtro_ativo = active;
                self.aplicar_filtros_visuais();
            }
            CardFuncao::MiraAuxiliar => self.mira.ativo = active,
            CardFuncao::Lupa => self.lupa.ativo = active,
            CardFuncao::LeitorFixo => {
                self.leitor.ativo_fixo = active;
                if !active {
                    self.leitor.parar_leitura();
                }
            }
            CardFuncao::LeitorMouse => {
                self.leitor.ativo_mouse = active;
                if !active {
                    self.leitor.parar_leitura();
                }
            }
            CardFuncao::ConfortoVisual => self.conforto.ativo = active,
        }
        self.config.marcar_sujo();
    }

    /// Applies the active profile's visual adjustments and colorblindness filters.
    pub(crate) fn aplicar_filtros_visuais(&self) {
        self.perfis[self.perfil_atual].aplicar_filtros_visuais(self.config.overlay_ativo);
    }

    /// Master switch: pauses or resumes all enabled modules without turning off
    /// their individual switches so active modules remain visible (greyed out).
    pub(crate) fn toggle_all_modules(&mut self) {
        self.config.overlay_ativo = !self.config.overlay_ativo;
        self.sincronizar_estado_overlay();
        self.config.marcar_sujo();
    }

    /// Applies or pauses real-time subsystems according to `config.overlay_ativo`.
    pub(crate) fn sincronizar_estado_overlay(&mut self) {
        let perfil = &self.perfis[self.perfil_atual];
        perfil.aplicar_filtros_visuais(self.config.overlay_ativo);

        if !self.config.overlay_ativo {
            self.leitor.parar_leitura();
        }
    }

    pub(crate) fn salvar_estado_no_perfil_atual(&mut self) {
        if let Some(perfil) = self.perfis.get_mut(self.perfil_atual) {
            perfil.atualizar_com_subsistemas(
                &self.leitor,
                &self.lupa,
                &self.mira,
                &self.conforto,
            );
        }
        self.config.perfis_salvos = self.perfis.clone();
        self.config.perfil_ativo_indice = self.perfil_atual;
        self.config.marcar_sujo();
    }

    pub(crate) fn trocar_perfil(&mut self, novo_indice: usize) {
        if novo_indice == self.perfil_atual || novo_indice >= self.perfis.len() {
            return;
        }
        self.salvar_estado_no_perfil_atual();
        self.editando_nome_perfil = false;
        self.editando_cards_perfil = false;
        self.limpar_estado_arraste();
        self.confirmando_exclusao_perfil = false;
        self.aplicar_perfil_indice(novo_indice);
    }

    fn aplicar_perfil_indice(&mut self, indice: usize) {
        self.perfil_atual = indice;
        self.perfis[indice].utilizado = true;
        self.config.perfil_ativo_indice = indice;

        let perfil = self.perfis[indice].clone();
        perfil.aplicar_ao_sistema(
            self.config.overlay_ativo,
            &mut self.leitor,
            &mut self.lupa,
            &mut self.mira,
            &mut self.conforto,
        );
        self.config.perfis_salvos = self.perfis.clone();
        self.config.marcar_sujo();
    }

    pub(crate) fn adicionar_novo_perfil(&mut self) {
        let numero = self.perfis.len() + 1;
        self.perfis
            .push(PerfilJogo::novo_padrao(format!("Perfil {}", numero), false));
        self.config.perfis_salvos = self.perfis.clone();
        self.config.marcar_sujo();
    }

    pub(crate) fn excluir_perfil_atual(&mut self) {
        if self.perfis.len() <= 1 {
            return;
        }
        self.perfis.remove(self.perfil_atual);
        self.editando_nome_perfil = false;
        self.editando_cards_perfil = false;
        self.limpar_estado_arraste();
        self.confirmando_exclusao_perfil = false;
        let novo_indice = self.perfil_atual.min(self.perfis.len() - 1);
        self.aplicar_perfil_indice(novo_indice);
    }

    pub(crate) fn adicionar_card_perfil(&mut self, card: CardFuncao) {
        if let Some(perfil) = self.perfis.get_mut(self.perfil_atual) {
            if !perfil.cards_ativos.contains(&card) {
                perfil.cards_ativos.push(card);
                perfil.utilizado = true;
            }
        }
        self.config.perfis_salvos = self.perfis.clone();
        self.config.marcar_sujo();
    }

    pub(crate) fn remover_card_perfil(&mut self, card: CardFuncao) {
        if let Some(perfil) = self.perfis.get_mut(self.perfil_atual) {
            perfil.cards_ativos.retain(|&c| c != card);
            perfil.utilizado = true;
        }

        if self.card_arrastando == Some(card) {
            self.limpar_estado_arraste();
        }

        self.set_module_active(card, false);
        self.salvar_estado_no_perfil_atual();
    }

    pub(crate) fn reordenar_card_perfil(&mut self, origem: CardFuncao, destino_idx: usize) {
        if let Some(perfil) = self.perfis.get_mut(self.perfil_atual) {
            if let Some(origem_idx) = perfil.cards_ativos.iter().position(|&c| c == origem) {
                if origem_idx != destino_idx && destino_idx < perfil.cards_ativos.len() {
                    let item = perfil.cards_ativos.remove(origem_idx);
                    perfil.cards_ativos.insert(destino_idx, item);
                    perfil.utilizado = true;
                }
            }
        }
        self.config.perfis_salvos = self.perfis.clone();
        self.config.marcar_sujo();
    }

    pub(crate) fn restaurar_ordem_cards_perfil(&mut self) {
        if let Some(perfil) = self.perfis.get_mut(self.perfil_atual) {
            perfil.cards_ativos = profile::default_cards_ativos();
            perfil.utilizado = true;
        }
        self.limpar_estado_arraste();
        self.config.perfis_salvos = self.perfis.clone();
        self.config.marcar_sujo();
    }
}