// src/app/gestao_perfis.rs
use crate::app::{profile, CardFuncao, GhostOverlayApp, PerfilJogo};
use crate::system::config::AppConfig;
use crate::resources::filters::{self, ModoDaltonismo};

impl GhostOverlayApp {
    pub(crate) fn salvar_estado_no_perfil_atual(&mut self) {
        if let Some(perfil) = self.perfis.get_mut(self.perfil_atual) {
            perfil.atualizar_com_estado(
                &self.config,
                &self.leitor,
                &self.lupa,
                &self.mira,
                &self.conforto,
            );
        }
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

        let perfil = self.perfis[indice].clone();
        perfil.aplicar_ao_sistema(
            &mut self.config,
            &mut self.audio,
            &mut self.leitor,
            &mut self.lupa,
            &mut self.mira,
            &mut self.conforto,
        );
    }

    pub(crate) fn adicionar_novo_perfil(&mut self) {
        let numero = self.perfis.len() + 1;
        let padrao = AppConfig::default();
        self.perfis.push(PerfilJogo::from_config(
            format!("Perfil {}", numero),
            false,
            &padrao,
        ));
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
    }

    pub(crate) fn remover_card_perfil(&mut self, card: CardFuncao) {
        if let Some(perfil) = self.perfis.get_mut(self.perfil_atual) {
            perfil.cards_ativos.retain(|&c| c != card);
            perfil.utilizado = true;
        }

        if self.card_arrastando == Some(card) {
            self.limpar_estado_arraste();
        }

        match card {
            CardFuncao::AjustesImagem => {
                self.config.contraste = 1.0;
                self.config.saturacao = 1.0;
                self.config.brilho = 0.0;
                crate::resources::filters::atualizar_filtros(
                    self.config.filtro_atual,
                    self.config.brilho,
                    self.config.contraste,
                    self.config.saturacao,
                    self.config.intensidade,
                );
            }
            CardFuncao::FiltroDaltonismo => {
                self.config.filtro_atual = ModoDaltonismo::Desativado;
                self.config.intensidade = 1.0;
                crate::resources::filters::atualizar_filtros(
                    self.config.filtro_atual,
                    self.config.brilho,
                    self.config.contraste,
                    self.config.saturacao,
                    self.config.intensidade,
                );
            }
            CardFuncao::LimitadorAudio => {
                self.config.limitador_ligado = false;
                self.audio.set_ativo(false);
            }
            CardFuncao::MiraAuxiliar => self.mira.ativo = false,
            CardFuncao::Lupa => self.lupa.ativo = false,
            CardFuncao::LeitorTela => self.leitor.ativo = false,
            CardFuncao::ConfortoVisual => self.conforto.ativo = false,
        }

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
    }

    pub(crate) fn restaurar_ordem_cards_perfil(&mut self) {
        if let Some(perfil) = self.perfis.get_mut(self.perfil_atual) {
            perfil.cards_ativos = profile::default_cards_ativos();
            perfil.utilizado = true;
        }
        self.limpar_estado_arraste();
    }
}