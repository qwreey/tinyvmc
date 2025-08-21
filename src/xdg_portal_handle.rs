use std::{ops::Deref, str::FromStr};

use ashpd::{
    AppID,
    desktop::{
        Session,
        global_shortcuts::{GlobalShortcuts, NewShortcut},
    },
};
use futures_util::stream::StreamExt;
use mlua::prelude::*;
use qwreey_utility_rs::{GetArcRwMap, LuaOkOr, TableBuilder, ToLuaResult};

async fn ashpd_bind_shortcuts(lua: Lua, vals: LuaMultiValue) -> LuaResult<()> {
    // 앱 데이터 언팩
    let appdata = lua.get_rw_map()?;
    let proxy = appdata
        .get_of::<GlobalShortcuts>()
        .lua_ok_or("Failed to retrieve GlobalShortcuts")?;
    let session = appdata
        .get_of::<Session<GlobalShortcuts>>()
        .lua_ok_or("Failed to retrieve Session")?;

    // 각 숏컷 테이블을 풀어서 NewShortcut 으로 변환
    let mut shortcuts = Vec::<NewShortcut>::with_capacity(vals.len());
    for (index, value) in vals.iter().enumerate() {
        let table = value.as_table().lua_ok_or_else(|| {
            format!("bindShortcuts accepts tables, got {}", value.type_name())
        })?;
        let id = table.get::<String>("id").map_err(|_| {
            LuaError::external(format!(
                "Failed to convert 'id' field to string in shortcut index {index}"
            ))
        })?;
        let trigger = table.get::<String>("trigger").map_err(|_| {
            LuaError::external(format!(
                "Failed to convert 'trigger' field to string in shortcut index {index}"
            ))
        })?;
        let description = table.get::<String>("description").map_err(|_| {
            LuaError::external(format!(
                "Failed to convert 'description' field to string in shortcut index {index}"
            ))
        })?;
        shortcuts.push(NewShortcut::new(id, description).preferred_trigger(Some(trigger.as_str())));
    }

    // 프록시에 바인드 추가
    proxy
        .bind_shortcuts(session.deref(), &shortcuts, None)
        .await
        .to_lua_result()?
        .response()
        .to_lua_result()?;
    tracing::debug!("Binding added by lua thread\n{:#?}", shortcuts);

    Ok(())
}

pub async fn init(lua: &Lua) -> Result<(), Box<dyn std::error::Error>> {
    let appdata = lua.to_owned().get_rw_map()?;

    if ashpd::is_sandboxed().await {
        ashpd::register_host_app(AppID::from_str("moe.qwreey.TinyVMC")?).await?;

        let shortcut_proxy = GlobalShortcuts::new().await?;
        let shortcut_session = shortcut_proxy.create_session().await?;
        let mut stream = shortcut_proxy.receive_activated().await?;
        appdata.insert_of(shortcut_proxy);
        appdata.insert_of(shortcut_session);
        tracing::info!("Desktop proxy initialized");

        tokio::spawn(async move {
            tracing::debug!("Loop started");
            while let Some(signal) = stream.next().await {
                tracing::info!("단축키 {} 감지됨", signal.shortcut_id());
                // // Lua에 정의된 전역 함수 `handle_action`을 가져와.
                // let handle_action: LuaFunction = lua_guard.globals().get("handle_action")?;
                // // 가져온 Lua 함수를 호출! `call_async`를 사용해서 비동기로 실행해.
                // handle_action.call_async::<_, ()>(id).await?;
            }
        });
    } else {
        tracing::info!("Application isn't sandboxed, skip xdg-portal support");
    }
    TableBuilder::from_global(lua, "portal")?
        .set("isSandboxed", ashpd::is_sandboxed().await)?
        .add_async_function("bindShortcuts", ashpd_bind_shortcuts)?;

    Ok(())
}
