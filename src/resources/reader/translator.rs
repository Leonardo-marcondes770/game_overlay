use std::sync::OnceLock;
use std::time::Duration;

use reqwest::blocking::Client;
use serde_json::Value;
use urlencoding::encode;

fn http_client() -> Option<&'static Client> {
    static CLIENT: OnceLock<Option<Client>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            Client::builder()
                .timeout(Duration::from_secs(4))
                .connect_timeout(Duration::from_secs(2))
                .build()
                .ok()
        })
        .as_ref()
}

pub fn traduzir_texto(texto: &str, idioma_origem: &str, idioma_destino: &str) -> Option<String> {
    if texto.trim().is_empty() {
        return None;
    }

    let url = format!(
        "https://translate.googleapis.com/translate_a/single?client=gtx&sl={}&tl={}&dt=t&q={}",
        idioma_origem,
        idioma_destino,
        encode(texto)
    );

    let client = http_client()?;
    let resposta = client.get(&url).send().ok()?.json::<Value>().ok()?;

    let mut traducao_completa = String::new();

    if let Some(linhas) = resposta.get(0).and_then(|v| v.as_array()) {
        for linha in linhas {
            if let Some(pedaco) = linha.get(0).and_then(|v| v.as_str()) {
                traducao_completa.push_str(pedaco);
                traducao_completa.push(' ');
            }
        }
    }

    let traducao_limpa = traducao_completa.trim().to_string();

    if traducao_limpa.is_empty() {
        None
    } else {
        Some(traducao_limpa)
    }
}