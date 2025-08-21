use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager,
    hotkey::{Code, HotKey, Modifiers},
};
use mlua::prelude::*;

pub fn init(_lua: &Lua) -> Result<(), Box<dyn std::error::Error>> {
    // Global hotkey 루프 생성
    let key = HotKey::new(Some(Modifiers::SUPER), Code::KeyO);
    let manager = GlobalHotKeyManager::new()?;
    manager.register(key)?;
    tokio::spawn(async move {
        let receiver = GlobalHotKeyEvent::receiver();
        loop {
            tracing::info!("{:#?}", receiver.recv());
        }
    });

    Ok(())
}
