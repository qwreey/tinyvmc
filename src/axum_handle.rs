use axum::{Router, extract::State, http::StatusCode, routing::post};
use mlua::prelude::*;
use qwreey_utility_rs::ErrToString;

pub async fn init(lua: &Lua) {
    // axum 소켓 생성
    let app = Router::new()
        .route("/", post(root))
        .with_state(lua.to_owned());
    let listener = tokio::net::TcpListener::bind("0.0.0.0:12000")
        .await
        .unwrap();
    tokio::spawn(async {
        axum::serve(listener, app).await.unwrap();
    });
}

async fn root(State(appdata): State<Lua>, body: String) -> (StatusCode, String) {
    let ret = appdata
        .load(&body)
        .eval_async::<Option<String>>()
        .await
        .err_to_string();
    if let Err(ref err) = ret {
        tracing::error!(
            "Failed to eval luau code for http request\nscript: {body}\nlua error: {err}"
        );
    }
    (
        match &ret {
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Ok(_) => StatusCode::OK,
        },
        match ret {
            Err(err) => err,
            Ok(res) => res.unwrap_or_else(|| String::from("")),
        },
    )
}
