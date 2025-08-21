mod axum_handle;
mod global_hotkey_handle;
mod vmc_handler;
mod xdg_portal_handle;

use clap::Parser;
use mlua::prelude::*;
use qwreey_utility_rs::ArcRwMap;
use tokio::fs;
use tracing_subscriber::{EnvFilter, prelude::*};

#[derive(clap::Parser, Clone)]
#[command(version, about)]
pub struct Command {
    #[arg(short, long)]
    script: Option<String>,

    #[arg(long)]
    http_bind: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let command = Command::parse();

    // 로거 설정
    tracing_subscriber::registry()
        // 로거 기본 설정
        .with(
            tracing_subscriber::fmt::layer()
                .compact()
                .with_line_number(true),
        )
        // 환경변수 불러오기
        .with(EnvFilter::from_default_env())
        .init();
    tracing::debug!("Logger configured");

    // 루아 컨텍스트 생성
    let lua = Lua::new();
    let appdata = ArcRwMap::new();
    lua.set_app_data(appdata.clone());
    appdata.insert_of(command.clone());
    tracing::info!("Luau context initialized");

    xdg_portal_handle::init(&lua).await?;
    global_hotkey_handle::init(&lua)?;
    axum_handle::init(&lua).await;
    vmc_handler::init(&lua).await?;

    // 루아 스크립트 실행
    if let Some(ref script_path) = command.script {
        let script_content = fs::read_to_string(script_path).await?;
        tracing::info!("Executing luau script file");
        lua.load(&script_content).exec_async().await.unwrap();
    }

    std::future::pending::<()>().await;
    Ok(())
}
