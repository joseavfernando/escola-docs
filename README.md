# Escola Docs

Sistema leve de extração de dados de documentos de identificação (BI / Cartão de Cidadão / Passaporte) desenvolvido **100% em Rust**, com frontend e backend, usando Docker.

O objetivo é permitir o registo rápido de alunos em atividades escolares, extraindo automaticamente os dados do documento, calculando a idade e gerando um JSON estruturado — com o mínimo de burocracia possível.

## Objetivo

- Extrair informações de documentos de identificação
- Calcular idade automaticamente
- Permitir cadastro simples em atividades escolares
- Gerar saída em JSON
- Ser leve, independente e fácil de correr numa escola

## Stack

- **Linguagem**: Rust (100%)
- **Frontend**: Leptos (WASM)
- **Backend**: Axum
- **Base de Dados**: SQLite
- **OCR**: Tesseract (chamado a partir do Rust)
- **Serialização**: serde + serde_json
- **Datas**: chrono
- **Containerização**: Docker + Docker Compose

## Funcionalidades

- [x] API REST em Rust
- [ ] Upload de imagem do documento
- [ ] Extração de dados via OCR
- [ ] Cálculo automático de idade
- [ ] Validação básica de dados
- [ ] Cadastro em atividades
- [ ] Interface web em Leptos
- [ ] Exportação em JSON
- [ ] Dockerizado

## Estrutura do Projeto

```text
escola-docs/
├── backend/           # API em Axum
├── frontend/          # Interface em Leptos
├── docker/            # Dockerfiles e docker-compose
├── data/              # Base de dados SQLite
├── Cargo.toml         # Workspace
└── README.md

Como corr (sem futuro)

docker compose up --build

===
