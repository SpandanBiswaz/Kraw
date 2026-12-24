use auto_launch::AutoLaunchBuilder;

/// Registers or removes Kraw from Windows `HKCU` auto-launch startup entries.
pub fn set_auto_launch(enabled: bool) -> Result<(), Box<dyn std::error::Error>> {
    let exe_path = std::env::current_exe()?;
    let exe_str = exe_path.to_string_lossy();

    let launcher = AutoLaunchBuilder::new()
        .set_app_name("Kraw")
        .set_app_path(&exe_str)
        .set_use_launch_agent(false)
        .build()?;

    if enabled {
        launcher.enable()?;
    } else if launcher.is_enabled()? {
        launcher.disable()?;
    }

    Ok(())
}
