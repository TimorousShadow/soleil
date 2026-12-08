#![allow(clippy::cargo_common_metadata)]

use mlua::prelude::*;

mod global;
mod globals;
mod library;
mod require;

const REGISTERED_MODULES: &str = "_REGISTEREDMODULES";

pub use self::global::LuneStandardGlobal;
pub use self::globals::version::set_global_version;
pub use self::library::LuneStandardLibrary;

/**
    Injects all standard globals into the given Lua state / VM.

    This **does not** include standard libraries - see `inject_std`.

    # Errors

    Errors when out of memory, or if *default* Lua globals are missing.
*/
pub fn inject_globals(lua: Lua) -> LuaResult<()> {
    for global in LuneStandardGlobal::ALL {
        lua.globals()
            .set(global.name(), global.create(lua.clone())?)?;
    }
    Ok(())
}

/**
    Injects all standard libraries into the given Lua state / VM.

    # Errors

    Errors when out of memory, or if *default* Lua globals are missing.
*/
pub fn inject_std(lua: Lua) -> LuaResult<()> {
    let registered =
        if let Some(table) = lua.named_registry_value::<Option<LuaTable>>(REGISTERED_MODULES)? {
            table
        } else {
            let table = lua.create_table()?;
            lua.set_named_registry_value(REGISTERED_MODULES, &table)?;
            table
        };
    let loader = lua.create_function(|lua, (modules, name): (LuaTable, LuaString)| {
        let name = name.to_str()?;
        let short = name
            .strip_prefix("@soleil/")
            .or_else(|| name.strip_prefix("@lune/"));
        let Some(library) = short.and_then(|short| {
            LuneStandardLibrary::ALL
                .iter()
                .find(|library| library.name() == short)
        }) else {
            return Ok(LuaValue::Nil);
        };
        let module = library.module(lua.clone())?;
        tracing::trace!(library = library.name(), "library created");
        modules.raw_set(format!("@soleil/{}", library.name()), &module)?;
        modules.raw_set(format!("@lune/{}", library.name()), &module)?;
        Ok(LuaValue::Table(module))
    })?;
    let metatable = lua.create_table()?;
    metatable.raw_set("__index", loader)?;
    registered.set_metatable(Some(metatable))
}
