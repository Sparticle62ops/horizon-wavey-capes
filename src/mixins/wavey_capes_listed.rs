// The mod's row in Options > Mods.
fn wavey_capes_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    mods.push(crate::game::native_hooks::NativeMod {
        id: crate::game::wavey_capes::wavey_capes::MOD_ID.into(),
        title: format!(
            "{} {}",
            crate::game::wavey_capes::wavey_capes::NAME,
            crate::game::wavey_capes::wavey_capes::VERSION
        ),
        description: crate::game::wavey_capes::wavey_capes::DESCRIPTION.into(),
        keys: Vec::new(),
    });
}
