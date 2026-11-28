//! Monta uma linha de status a partir do IPC do niri (`niri msg --json`) e da bateria.

use serde_json::Value;
use std::fs;
use std::process::Command;

#[derive(Debug, Default, PartialEq)]
pub struct Status {
    pub workspace: Option<String>,
    pub janela: Option<String>,
    pub bateria: Option<u8>,
}

/// Extrai o workspace ativo de `niri msg --json workspaces`.
pub fn workspace_ativo(json: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json).ok()?;
    let lista = v.as_array()?;
    let ativo = lista.iter().find(|w| w["is_focused"].as_bool().unwrap_or(false))
        .or_else(|| lista.iter().find(|w| w["is_active"].as_bool().unwrap_or(false)))?;
    Some(match ativo["name"].as_str() {
        Some(nome) if !nome.is_empty() => nome.to_string(),
        _ => ativo["idx"].as_u64()?.to_string(),
    })
}

/// Extrai o título da janela em foco de `niri msg --json focused-window`.
pub fn janela_em_foco(json: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json).ok()?;
    if v.is_null() {
        return None;
    }
    let titulo = v["title"].as_str().filter(|t| !t.is_empty())
        .or_else(|| v["app_id"].as_str())?;
    Some(truncar(titulo, 60))
}

fn truncar(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let corte: String = s.chars().take(max - 1).collect();
        format!("{corte}…")
    }
}

fn niri(args: &[&str]) -> Option<String> {
    let saida = Command::new("niri").arg("msg").arg("--json").args(args).output().ok()?;
    if !saida.status.success() {
        return None;
    }
    String::from_utf8(saida.stdout).ok()
}

/// Lê a capacidade da primeira fonte do tipo "Battery" em /sys (ignora adaptadores AC).
pub fn bateria() -> Option<u8> {
    for entrada in fs::read_dir("/sys/class/power_supply").ok()?.flatten() {
        let tipo = fs::read_to_string(entrada.path().join("type")).unwrap_or_default();
        if tipo.trim() != "Battery" {
            continue;
        }
        let caminho = entrada.path().join("capacity");
        if let Ok(texto) = fs::read_to_string(caminho) {
            if let Ok(n) = texto.trim().parse::<u8>() {
                return Some(n);
            }
        }
    }
    None
}

pub fn coletar() -> Status {
    Status {
        workspace: niri(&["workspaces"]).and_then(|j| workspace_ativo(&j)),
        janela: niri(&["focused-window"]).and_then(|j| janela_em_foco(&j)),
        bateria: bateria(),
    }
}

pub fn formatar(s: &Status) -> String {
    let mut partes = Vec::new();
    if let Some(w) = &s.workspace {
        partes.push(format!("[{w}]"));
    }
    if let Some(j) = &s.janela {
        partes.push(j.clone());
    }
    if let Some(b) = s.bateria {
        partes.push(format!("bat {b}%"));
    }
    if partes.is_empty() {
        "niri: sem dados".into()
    } else {
        partes.join("  |  ")
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn workspace_em_foco_pelo_nome() {
        let json = r#"[{"idx":1,"name":null,"is_active":false,"is_focused":false},
                       {"idx":2,"name":"web","is_active":true,"is_focused":true}]"#;
        assert_eq!(workspace_ativo(json), Some("web".into()));
    }

    #[test]
    fn workspace_sem_nome_usa_indice() {
        let json = r#"[{"idx":3,"name":null,"is_active":true,"is_focused":true}]"#;
        assert_eq!(workspace_ativo(json), Some("3".into()));
    }

    #[test]
    fn janela_nula_e_titulo_longo() {
        assert_eq!(janela_em_foco("null"), None);
        let longo = format!(r#"{{"title":"{}","app_id":"x"}}"#, "a".repeat(100));
        let t = janela_em_foco(&longo).unwrap();
        assert_eq!(t.chars().count(), 60);
        assert!(t.ends_with('…'));
    }

    #[test]
    fn formata_com_e_sem_dados() {
        let s = Status { workspace: Some("1".into()), janela: None, bateria: Some(80) };
        assert_eq!(formatar(&s), "[1]  |  bat 80%");
        assert_eq!(formatar(&Status::default()), "niri: sem dados");
    }
}
