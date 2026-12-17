// Copyright 2026 System76 <info@system76.com>
//
// SPDX-License-Identifier: GPL-3.0-only

use std::{
    fs,
    path::{Path, PathBuf},
};

struct SysfsPaths {
    brightness: PathBuf,
    mode: PathBuf,
    save: PathBuf,
}

impl SysfsPaths {
    fn new(name: &str) -> anyhow::Result<Self> {
        let base = Path::new(match name {
            "off" => "/sys/class/leds/system76_thelio_io::button_off",
            "suspend" => "/sys/class/leds/system76_thelio_io::button_suspend",
            "on" => "/sys/class/leds/system76_thelio_io::button_on",
            _ => return Err(anyhow::anyhow!("Invalid LED state {:?}", name)),
        });

        let brightness = base.join("brightness");
        let mode = base.join("mode");
        let save = base.join("save");

        if !base.exists() || !brightness.exists() || !mode.exists() || !save.exists() {
            return Err(anyhow::anyhow!("No kernel interface found for LED state {:?}", name));
        }

        Ok(SysfsPaths { brightness, mode, save })
    }
}

pub(crate) fn get_thelio_led(name: &str) -> anyhow::Result<(u8, u8)> {
    let paths = SysfsPaths::new(name)?;

    let brightness_str = fs::read_to_string(&paths.brightness)?;
    let mode_str = fs::read_to_string(&paths.mode)?;

    let brightness = brightness_str.trim().parse::<u8>()?;
    let mode = mode_str.trim().parse::<u8>()?;

    Ok((brightness, mode))
}

pub(crate) fn set_thelio_led(
    name: &str,
    brightness: u8,
    mode: u8,
    save: bool,
) -> anyhow::Result<()> {
    let paths = SysfsPaths::new(name)?;

    fs::write(&paths.brightness, format!("{}", brightness))?;
    fs::write(&paths.mode, format!("{}", mode))?;
    if save {
        fs::write(&paths.save, "1")?;
    }

    Ok(())
}
