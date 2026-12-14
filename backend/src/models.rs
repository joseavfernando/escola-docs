use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Clone)]
pub struct Registo {
    pub id: String,
    pub nome: String,
    pub data_nascimento: String,
    pub idade: i32,
    pub numero_documento: Option<String>,
    pub tipo_documento: Option<String>,
    pub atividade: Option<String>,
    pub criado_em: String,
}

#[derive(Debug, Deserialize)]
pub struct NovoRegisto {
    pub nome: String,
    pub data_nascimento: String, // formato: YYYY-MM-DD
    pub numero_documento: Option<String>,
    pub tipo_documento: Option<String>,
    pub atividade: Option<String>,
}