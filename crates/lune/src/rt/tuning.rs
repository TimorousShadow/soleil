use std::env;

use mlua::prelude::*;

fn env_number(name: &str) -> Option<i64> {
    env::var(name)
        .ok()
        .and_then(|value| value.trim().parse().ok())
}

#[must_use]
pub fn compiler() -> LuaCompiler {
    let level = env_number("SOLEIL_LUAU_OPTIMIZATION").map_or(2, |value| value.clamp(0, 2));
    let types = env_number("SOLEIL_LUAU_TYPE_INFO").map_or(1, |value| value.clamp(0, 1));
    LuaCompiler::new()
        .set_optimization_level(level as u8)
        .set_type_info_level(types as u8)
}

pub fn apply(lua: &Lua) {
    lua.set_compiler(compiler());
    let inliner = env_number("SOLEIL_JIT_INLINER").is_none_or(|value| value != 0);
    lua.set_jit_options(LuauJitOptions::new().inliner(inliner));
    if let Some(goal) = env_number("SOLEIL_GC_GOAL") {
        let goal = goal.clamp(100, 1000) as i32;
        lua.gc_set_mode(LuaGcMode::Incremental(LuaGcIncParams::default().goal(goal)));
    }
}
