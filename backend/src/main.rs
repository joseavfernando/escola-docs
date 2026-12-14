use axum::{
    routing::get,
    Json, Router,
};
use serde::Serialize;
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};

// Esta é uma Struct. Em Rust usamos structs para representar dados.
#[derive(Serialize)]
struct HealthCheck {
    status: String,
    message: String,
}

// Função assíncrona que devolve JSON
async fn health_check() -> Json<HealthCheck> {
    Json(HealthCheck {
        status: "ok".to_string(),
        message: "Backend do Escola Docs a funcionar!".to_string(),
    })
}

#[tokio::main]
async fn main() {
    // Configuração de CORS (para o frontend conseguir falar com o backend depois)
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Criação das rotas
    let app = Router::new()
        .route("/api/health", get(health_check))
        .layer(cors);

    // Endereço onde o servidor vai escutar
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Servidor a correr em http://{}", addr);

    // Iniciar o servidor
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}