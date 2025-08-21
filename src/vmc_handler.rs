use mlua::prelude::*;
use qwreey_utility_rs::{GetArcRwMap, LuaOkOr, TableBuilder, ToLuaResult};
use std::{collections::HashMap, sync::Arc};
use tokio::time::{Duration, Instant};
use vmc::{ApplyBlendShapes, BlendShape, VMCSocket};

pub async fn vmc_send(lua: Lua, (key, value): (String, f32)) -> LuaResult<()> {
    let appdata = lua.get_rw_map()?;

    let performer = appdata
        .get_of::<Arc<VMCSocket>>()
        .lua_ok_or("Failed to retrieve VMCSocket")?;
    performer
        .send(BlendShape::new(key, value))
        .await
        .to_lua_result()?;

    Ok(())
}

pub async fn vmc_apply(lua: Lua, _: ()) -> LuaResult<()> {
    let appdata = lua.get_rw_map()?;

    let performer = appdata
        .get_of::<Arc<VMCSocket>>()
        .lua_ok_or("Failed to retrieve VMCSocket")?;
    performer.send(ApplyBlendShapes).await.to_lua_result()?;

    Ok(())
}

pub fn vmc_set_persistent(lua: &Lua, (key, value): (String, f32)) -> LuaResult<()> {
    let appdata = lua.get_rw_map()?;
    let mut map = appdata
        .get_of_mut::<PersistentBlendShapes>()
        .lua_ok_or("Failed to retrieve PersistentBlendShapes")?;
    map.inner.insert(key, value);
    Ok(())
}

pub fn vmc_get_persistent(lua: &Lua, key: String) -> LuaResult<Option<f32>> {
    let appdata = lua.get_rw_map()?;
    let map = appdata
        .get_of::<PersistentBlendShapes>()
        .lua_ok_or("Failed to retrieve PersistentBlendShapes")?;
    Ok(map.inner.get(&key).copied())
}

// TOOD: transition

struct PersistentBlendShapes {
    inner: HashMap<String, f32>,
}

pub async fn init(lua: &Lua) -> Result<(), Box<dyn std::error::Error>> {
    let appdata = lua.get_rw_map()?;
    let performer = Arc::new(vmc::performer!().await?);
    appdata.insert_of::<Arc<VMCSocket>>(performer.clone());

    // lua 에 메서드 공개
    TableBuilder::from_global(lua, "performer")?
        .add_async_function("send", vmc_send)?
        .add_async_function("apply", vmc_apply)?
        .add_function("setPersistent", vmc_set_persistent)?
        .add_function("getPersistent", vmc_get_persistent)?;

    // persistent 를 지속적으로 업데이트
    appdata.insert_of(PersistentBlendShapes {
        inner: HashMap::new(),
    });
    tokio::spawn(async move {
        loop {
            let now = Instant::now();
            let map = appdata.get_of::<PersistentBlendShapes>().unwrap();
            for (key, value) in &map.inner {
                performer
                    .send(BlendShape::new(key, value.to_owned()))
                    .await
                    .unwrap();
            }
            performer.send(ApplyBlendShapes).await.unwrap();
            drop(map);
            tokio::time::sleep_until(now + Duration::from_millis(16)).await;
        }
    });

    Ok(())
}
