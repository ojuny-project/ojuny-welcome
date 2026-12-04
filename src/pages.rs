#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageKind {
    Options,
    Style,
    Hardware,
    Sources,
    SettingsGui,
}

#[derive(Debug, Clone, Copy)]
pub struct ControlSpec {
    pub path: &'static str,
    pub group: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct PageSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub icon: &'static str,
    pub kind: PageKind,
    pub controls: &'static [ControlSpec],
}

const fn control(path: &'static str, group: &'static str) -> ControlSpec {
    ControlSpec { path, group }
}

pub static PAGES: &[PageSpec] = &[
    PageSpec {
        id: "monitors",
        title: "Monitors",
        subtitle: "Arrange your displays and set their position.",
        icon: "preferences-desktop-display-symbolic",
        kind: PageKind::Options,
        controls: &[control("services.nix-settings-gui.monitors", "Monitors")],
    },
    PageSpec {
        id: "audio",
        title: "Audio",
        subtitle: "Choose the PipeWire server settings.",
        icon: "audio-card-symbolic",
        kind: PageKind::Options,
        controls: &[
            control("ojuny.audio.enable", "Audio"),
            control("ojuny.audio.sampleRate", "Audio"),
            control("ojuny.audio.quantum", "Audio"),
            control("ojuny.audio.jack", "Audio"),
        ],
    },
    PageSpec {
        id: "browser",
        title: "Browser",
        subtitle: "Pick the default web browser.",
        icon: "web-browser-symbolic",
        kind: PageKind::Options,
        controls: &[control("ojuny.browser.selected", "Browser")],
    },
    PageSpec {
        id: "layout",
        title: "Layout",
        subtitle: "Choose the default window layout.",
        icon: "view-grid-symbolic",
        kind: PageKind::Options,
        controls: &[control("ojuny.workspaces.defaultLayout", "Workspaces")],
    },
    PageSpec {
        id: "style",
        title: "UI config",
        subtitle: "Pick a starting bar and dock layout.",
        icon: "preferences-desktop-theme-symbolic",
        kind: PageKind::Style,
        controls: &[
            control("ojuny.dux.barPreset", "Bar"),
            control("desktop.ojuny.dux.dockConfigs.dock.enabled", "Dock"),
            control("desktop.ojuny.dux.settings.launcherStyle", "Launcher"),
            control("desktop.ojuny.dux.settings.dankLauncherV2Size", "Launcher"),
            control("ojuny.menu.toggleTarget", "Menu"),
        ],
    },
    PageSpec {
        id: "appearance",
        title: "Appearance",
        subtitle: "Choose the palette, fonts, and icon theme.",
        icon: "preferences-desktop-font-symbolic",
        kind: PageKind::Options,
        controls: &[
            control("stylix.polarity", "Theme"),
            control("ojuny.style.palette", "Theme"),
            control("stylix.fonts.sansSerif.name", "Fonts"),
            control("stylix.fonts.monospace.name", "Fonts"),
            control("stylix.icons.dark", "Icons"),
            control("stylix.icons.light", "Icons"),
        ],
    },
    PageSpec {
        id: "settings-gui",
        title: "Settings GUI",
        subtitle: "Choose how the settings window looks and behaves.",
        icon: "preferences-system-symbolic",
        kind: PageKind::SettingsGui,
        controls: &[],
    },
    PageSpec {
        id: "hardware",
        title: "Hardware",
        subtitle: "Confirm the detected profile or choose one manually.",
        icon: "computer-symbolic",
        kind: PageKind::Hardware,
        controls: &[
            control("ojuny.hardware.profile", "Hardware profile"),
            control("ojuny.gpu", "Graphics override"),
        ],
    },
    PageSpec {
        id: "boot",
        title: "Boot",
        subtitle: "Configure multiboot support and the recovery UKI.",
        icon: "system-reboot-symbolic",
        kind: PageKind::Options,
        controls: &[
            control("ojuny.multiboot.enable", "Boot entries"),
            control("ojuny.recovery.enable", "Boot entries"),
        ],
    },
    PageSpec {
        id: "apps",
        title: "Applications",
        subtitle: "Enable the applications you want on first boot.",
        icon: "system-software-install-symbolic",
        kind: PageKind::Options,
        controls: &[
            control("programs.steam.enable", "Applications"),
            control("ojuny.apps.vesktop.enable", "Applications"),
            control("ojuny.apps.office.enable", "Applications"),
            control("ojuny.apps.office.craftAll", "Applications"),
            control("ojuny.apps.obsidian.enable", "Applications"),
            control("ojuny.apps.multimedia.obs", "Applications"),
            control("ojuny.apps.multimedia.gimp", "Applications"),
            control("ojuny.apps.multimedia.kdenlive", "Applications"),
        ],
    },
    PageSpec {
        id: "sources",
        title: "Sources",
        subtitle: "Pick the nixpkgs channel and how Ojuny tools are built.",
        icon: "folder-download-symbolic",
        kind: PageKind::Sources,
        controls: &[
            control("ojuny.binaries.mode", "Tool sources"),
            control("ojuny.manual.source", "Manual"),
        ],
    },
    PageSpec {
        id: "nix",
        title: "Nix settings",
        subtitle: "Set the first-boot Nix defaults.",
        icon: "nix-snowflake-symbolic",
        kind: PageKind::Options,
        controls: &[
            control("nixpkgs.config.allowUnfree", "Packages"),
            control("nix.settings.auto-optimise-store", "Store"),
            control("nix.gc.automatic", "Garbage collection"),
            control("nix.settings.max-jobs", "Build"),
        ],
    },
    PageSpec {
        id: "compatibility",
        title: "App compatibility",
        subtitle: "Enable AppImage and Windows file support.",
        icon: "application-x-executable",
        kind: PageKind::Options,
        controls: &[
            control("ojuny.appimage.enable", "AppImage"),
            control("ojuny.raven.enable", "Windows applications"),
        ],
    },
    PageSpec {
        id: "patches",
        title: "Patches",
        subtitle: "Enable the patches included with the template.",
        icon: "applications-system-symbolic",
        kind: PageKind::Options,
        controls: &[
            control("ojuny.patches", "Patches engine"),
            control("ojuny.patch.development.enable", "Patches"),
            control("ojuny.patch.docker.enable", "Patches"),
            control("ojuny.patch.flatpak.enable", "Patches"),
            control("ojuny.patch.nixshell.enable", "Patches"),
            control("ojuny.patch.remoteDesktop.enable", "Patches"),
            control("ojuny.patch.virt.enable", "Patches"),
        ],
    },
];

pub fn page(id: &str) -> Option<&'static PageSpec> {
    PAGES.iter().find(|page| page.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn spec(id: &str) -> &'static PageSpec {
        page(id).unwrap()
    }

    #[test]
    // INVENTORY: pages.1.1
    fn page_spec_matches_monitors_identity() {
        let page = spec("monitors");
        assert_eq!(page.id, "monitors");
        assert_eq!(page.title, "Monitors");
        assert_eq!(page.kind, PageKind::Options);
    }

    #[test]
    // INVENTORY: pages.1.2
    fn page_spec_matches_monitors_subtitle() {
        assert_eq!(
            spec("monitors").subtitle,
            "Arrange your displays and set their position."
        );
    }

    #[test]
    // INVENTORY: pages.1.3
    fn page_spec_matches_monitors_icon() {
        assert_eq!(
            spec("monitors").icon,
            "preferences-desktop-display-symbolic"
        );
    }

    #[test]
    // INVENTORY: pages.1.4
    fn page_spec_matches_monitors_control() {
        let page = spec("monitors");
        assert_eq!(page.controls.len(), 1);
        assert_eq!(page.controls[0].path, "services.nix-settings-gui.monitors");
        assert_eq!(page.controls[0].group, "Monitors");
    }

    #[test]
    // INVENTORY: pages.1.6
    fn page_lookup_finds_every_page() {
        for page in PAGES {
            assert!(self::page(page.id).is_some());
        }
    }

    #[test]
    // INVENTORY: pages.2.1
    fn page_spec_matches_audio_identity() {
        let page = spec("audio");
        assert_eq!(page.id, "audio");
        assert_eq!(page.title, "Audio");
        assert_eq!(page.kind, PageKind::Options);
    }

    #[test]
    // INVENTORY: pages.2.2
    fn page_spec_matches_audio_subtitle() {
        assert_eq!(
            spec("audio").subtitle,
            "Choose the PipeWire server settings."
        );
    }

    #[test]
    // INVENTORY: pages.2.3
    fn page_spec_matches_audio_icon() {
        assert_eq!(spec("audio").icon, "audio-card-symbolic");
    }

    #[test]
    // INVENTORY: pages.2.4
    fn page_spec_matches_audio_controls() {
        let paths: Vec<&str> = spec("audio")
            .controls
            .iter()
            .map(|control| control.path)
            .collect();
        assert_eq!(
            paths,
            [
                "ojuny.audio.enable",
                "ojuny.audio.sampleRate",
                "ojuny.audio.quantum",
                "ojuny.audio.jack"
            ]
        );
    }

    #[test]
    // INVENTORY: pages.2.5
    fn page_spec_matches_audio_group() {
        for control in spec("audio").controls {
            assert_eq!(control.group, "Audio");
        }
    }

    #[test]
    // INVENTORY: pages.2.7
    fn page_lookup_finds_audio() {
        assert_eq!(spec("audio").id, "audio");
    }

    #[test]
    // INVENTORY: pages.3.1
    fn page_spec_matches_browser_identity() {
        let page = spec("browser");
        assert_eq!(page.id, "browser");
        assert_eq!(page.title, "Browser");
        assert_eq!(page.kind, PageKind::Options);
    }

    #[test]
    // INVENTORY: pages.3.2
    fn page_spec_matches_browser_subtitle() {
        assert_eq!(spec("browser").subtitle, "Pick the default web browser.");
    }

    #[test]
    // INVENTORY: pages.3.3
    fn page_spec_matches_browser_icon() {
        assert_eq!(spec("browser").icon, "web-browser-symbolic");
    }

    #[test]
    // INVENTORY: pages.3.4
    fn page_spec_matches_browser_control() {
        let page = spec("browser");
        assert_eq!(page.controls.len(), 1);
        assert_eq!(page.controls[0].path, "ojuny.browser.selected");
        assert_eq!(page.controls[0].group, "Browser");
    }

    #[test]
    // INVENTORY: pages.3.6
    fn page_lookup_finds_browser() {
        assert_eq!(spec("browser").id, "browser");
    }

    #[test]
    // INVENTORY: pages.4.1
    fn page_spec_matches_layout_identity() {
        let page = spec("layout");
        assert_eq!(page.id, "layout");
        assert_eq!(page.title, "Layout");
        assert_eq!(page.kind, PageKind::Options);
    }

    #[test]
    // INVENTORY: pages.4.2
    fn page_spec_matches_layout_subtitle() {
        assert_eq!(spec("layout").subtitle, "Choose the default window layout.");
    }

    #[test]
    // INVENTORY: pages.4.3
    fn page_spec_matches_layout_icon() {
        assert_eq!(spec("layout").icon, "view-grid-symbolic");
    }

    #[test]
    // INVENTORY: pages.4.4
    fn page_spec_matches_layout_control() {
        let page = spec("layout");
        assert_eq!(page.controls.len(), 1);
        assert_eq!(page.controls[0].path, "ojuny.workspaces.defaultLayout");
        assert_eq!(page.controls[0].group, "Workspaces");
    }

    #[test]
    // INVENTORY: pages.4.6
    fn page_lookup_finds_layout() {
        assert_eq!(spec("layout").id, "layout");
    }

    #[test]
    // INVENTORY: pages.5.1
    fn page_spec_matches_style_identity() {
        let page = spec("style");
        assert_eq!(page.id, "style");
        assert_eq!(page.title, "UI config");
        assert_eq!(page.kind, PageKind::Style);
    }

    #[test]
    // INVENTORY: pages.5.2
    fn page_spec_matches_style_subtitle() {
        assert_eq!(
            spec("style").subtitle,
            "Pick a starting bar and dock layout."
        );
    }

    #[test]
    // INVENTORY: pages.5.3
    fn page_spec_matches_style_icon() {
        assert_eq!(spec("style").icon, "preferences-desktop-theme-symbolic");
    }

    #[test]
    // INVENTORY: pages.5.4
    fn page_spec_matches_style_controls() {
        let paths: Vec<&str> = spec("style")
            .controls
            .iter()
            .map(|control| control.path)
            .collect();
        assert_eq!(
            paths,
            [
                "ojuny.dux.barPreset",
                "desktop.ojuny.dux.dockConfigs.dock.enabled",
                "desktop.ojuny.dux.settings.launcherStyle",
                "desktop.ojuny.dux.settings.dankLauncherV2Size",
                "ojuny.menu.toggleTarget"
            ]
        );
    }

    #[test]
    // INVENTORY: pages.5.5
    fn page_spec_matches_style_groups() {
        let groups: Vec<&str> = spec("style")
            .controls
            .iter()
            .map(|control| control.group)
            .collect();
        assert_eq!(groups, ["Bar", "Dock", "Launcher", "Launcher", "Menu"]);
    }

    #[test]
    // INVENTORY: pages.6.1
    fn page_spec_matches_appearance_identity() {
        let page = spec("appearance");
        assert_eq!(page.id, "appearance");
        assert_eq!(page.title, "Appearance");
        assert_eq!(page.kind, PageKind::Options);
    }

    #[test]
    // INVENTORY: pages.6.2
    fn page_spec_matches_appearance_subtitle() {
        assert_eq!(
            spec("appearance").subtitle,
            "Choose the palette, fonts, and icon theme."
        );
    }

    #[test]
    // INVENTORY: pages.6.3
    fn page_spec_matches_appearance_icon() {
        assert_eq!(spec("appearance").icon, "preferences-desktop-font-symbolic");
    }

    #[test]
    // INVENTORY: pages.6.4
    fn page_spec_matches_appearance_controls() {
        let paths: Vec<&str> = spec("appearance")
            .controls
            .iter()
            .map(|control| control.path)
            .collect();
        assert_eq!(
            paths,
            [
                "stylix.polarity",
                "ojuny.style.palette",
                "stylix.fonts.sansSerif.name",
                "stylix.fonts.monospace.name",
                "stylix.icons.dark",
                "stylix.icons.light"
            ]
        );
    }

    #[test]
    // INVENTORY: pages.6.5
    fn page_spec_matches_appearance_groups() {
        let groups: Vec<&str> = spec("appearance")
            .controls
            .iter()
            .map(|control| control.group)
            .collect();
        assert_eq!(
            groups,
            ["Theme", "Theme", "Fonts", "Fonts", "Icons", "Icons"]
        );
    }

    #[test]
    // INVENTORY: pages.6.7
    fn page_lookup_finds_appearance() {
        assert_eq!(spec("appearance").id, "appearance");
    }

    #[test]
    // INVENTORY: pages.7.1
    fn page_spec_matches_settings_gui_identity() {
        let page = spec("settings-gui");
        assert_eq!(page.id, "settings-gui");
        assert_eq!(page.title, "Settings GUI");
        assert_eq!(page.kind, PageKind::SettingsGui);
    }

    #[test]
    // INVENTORY: pages.7.2
    fn page_spec_matches_settings_gui_subtitle() {
        assert_eq!(
            spec("settings-gui").subtitle,
            "Choose how the settings window looks and behaves."
        );
    }

    #[test]
    // INVENTORY: pages.7.3
    fn page_spec_matches_settings_gui_icon() {
        assert_eq!(spec("settings-gui").icon, "preferences-system-symbolic");
    }

    #[test]
    // INVENTORY: pages.7.4
    fn page_spec_matches_settings_gui_has_no_controls() {
        assert!(spec("settings-gui").controls.is_empty());
    }

    #[test]
    // INVENTORY: pages.7.5
    fn page_ids_are_unique() {
        let mut ids = HashSet::new();
        for page in PAGES {
            assert!(ids.insert(page.id), "duplicate page id: {}", page.id);
            if page.kind != PageKind::SettingsGui {
                assert!(
                    !page.controls.is_empty(),
                    "page has no controls: {}",
                    page.id
                );
            }
        }
    }

    #[test]
    // INVENTORY: pages.8.1
    fn page_spec_matches_hardware_identity() {
        let page = spec("hardware");
        assert_eq!(page.id, "hardware");
        assert_eq!(page.title, "Hardware");
        assert_eq!(page.kind, PageKind::Hardware);
    }

    #[test]
    // INVENTORY: pages.8.2
    fn page_spec_matches_hardware_subtitle() {
        assert_eq!(
            spec("hardware").subtitle,
            "Confirm the detected profile or choose one manually."
        );
    }

    #[test]
    // INVENTORY: pages.8.3
    fn page_spec_matches_hardware_icon() {
        assert_eq!(spec("hardware").icon, "computer-symbolic");
    }

    #[test]
    // INVENTORY: pages.8.4
    fn page_spec_matches_hardware_controls() {
        let paths: Vec<&str> = spec("hardware")
            .controls
            .iter()
            .map(|control| control.path)
            .collect();
        assert_eq!(paths, ["ojuny.hardware.profile", "ojuny.gpu"]);
    }

    #[test]
    // INVENTORY: pages.8.5
    fn page_spec_matches_hardware_groups() {
        let groups: Vec<&str> = spec("hardware")
            .controls
            .iter()
            .map(|control| control.group)
            .collect();
        assert_eq!(groups, ["Hardware profile", "Graphics override"]);
    }

    #[test]
    // INVENTORY: pages.8.7
    fn page_lookup_finds_hardware() {
        assert_eq!(spec("hardware").id, "hardware");
    }

    #[test]
    // INVENTORY: pages.9.1
    fn page_spec_matches_boot_identity() {
        let page = spec("boot");
        assert_eq!(page.id, "boot");
        assert_eq!(page.title, "Boot");
        assert_eq!(page.kind, PageKind::Options);
    }

    #[test]
    // INVENTORY: pages.9.2
    fn page_spec_matches_boot_subtitle() {
        assert_eq!(
            spec("boot").subtitle,
            "Configure multiboot support and the recovery UKI."
        );
    }

    #[test]
    // INVENTORY: pages.9.3
    fn page_spec_matches_boot_icon() {
        assert_eq!(spec("boot").icon, "system-reboot-symbolic");
    }

    #[test]
    // INVENTORY: pages.9.4
    fn page_spec_matches_boot_controls() {
        let page = spec("boot");
        let paths: Vec<&str> = page.controls.iter().map(|control| control.path).collect();
        assert_eq!(paths, ["ojuny.multiboot.enable", "ojuny.recovery.enable"]);
        for control in page.controls {
            assert_eq!(control.group, "Boot entries");
        }
    }

    #[test]
    // INVENTORY: pages.10.1
    fn page_spec_matches_apps_identity() {
        let page = spec("apps");
        assert_eq!(page.id, "apps");
        assert_eq!(page.title, "Applications");
        assert_eq!(page.kind, PageKind::Options);
    }

    #[test]
    // INVENTORY: pages.10.2
    fn page_spec_matches_apps_subtitle() {
        assert_eq!(
            spec("apps").subtitle,
            "Enable the applications you want on first boot."
        );
    }

    #[test]
    // INVENTORY: pages.10.3
    fn page_spec_matches_apps_icon() {
        assert_eq!(spec("apps").icon, "system-software-install-symbolic");
    }

    #[test]
    // INVENTORY: pages.10.4
    fn page_spec_matches_apps_controls() {
        let paths: Vec<&str> = spec("apps")
            .controls
            .iter()
            .map(|control| control.path)
            .collect();
        assert_eq!(
            paths,
            [
                "programs.steam.enable",
                "ojuny.apps.vesktop.enable",
                "ojuny.apps.office.enable",
                "ojuny.apps.office.craftAll",
                "ojuny.apps.obsidian.enable",
                "ojuny.apps.multimedia.obs",
                "ojuny.apps.multimedia.gimp",
                "ojuny.apps.multimedia.kdenlive"
            ]
        );
    }

    #[test]
    // INVENTORY: pages.10.5
    fn page_spec_matches_apps_group() {
        for control in spec("apps").controls {
            assert_eq!(control.group, "Applications");
        }
    }

    #[test]
    // INVENTORY: pages.10.7
    fn page_lookup_finds_apps() {
        assert_eq!(spec("apps").id, "apps");
    }

    #[test]
    // INVENTORY: pages.11.1
    fn page_spec_matches_sources_identity() {
        let page = spec("sources");
        assert_eq!(page.id, "sources");
        assert_eq!(page.title, "Sources");
        assert_eq!(page.kind, PageKind::Sources);
    }

    #[test]
    // INVENTORY: pages.11.2
    fn page_spec_matches_sources_subtitle() {
        assert_eq!(
            spec("sources").subtitle,
            "Pick the nixpkgs channel and how Ojuny tools are built."
        );
    }

    #[test]
    // INVENTORY: pages.11.3
    fn page_spec_matches_sources_icon() {
        assert_eq!(spec("sources").icon, "folder-download-symbolic");
    }

    #[test]
    // INVENTORY: pages.11.4
    fn page_spec_matches_sources_controls() {
        let page = spec("sources");
        let paths: Vec<&str> = page.controls.iter().map(|control| control.path).collect();
        assert_eq!(paths, ["ojuny.binaries.mode", "ojuny.manual.source"]);
        let groups: Vec<&str> = page.controls.iter().map(|control| control.group).collect();
        assert_eq!(groups, ["Tool sources", "Manual"]);
    }

    #[test]
    // INVENTORY: sources.2.1
    fn page_spec_matches_sources_tool_mode() {
        let control = spec("sources").controls[0];
        assert_eq!(control.path, "ojuny.binaries.mode");
        assert_eq!(control.group, "Tool sources");
    }

    #[test]
    // INVENTORY: sources.2.2
    fn page_spec_matches_sources_manual() {
        let control = spec("sources").controls[1];
        assert_eq!(control.path, "ojuny.manual.source");
        assert_eq!(control.group, "Manual");
    }

    #[test]
    // INVENTORY: pages.12.1
    fn page_spec_matches_nix_identity() {
        let page = spec("nix");
        assert_eq!(page.id, "nix");
        assert_eq!(page.title, "Nix settings");
        assert_eq!(page.kind, PageKind::Options);
    }

    #[test]
    // INVENTORY: pages.12.2
    fn page_spec_matches_nix_subtitle() {
        assert_eq!(spec("nix").subtitle, "Set the first-boot Nix defaults.");
    }

    #[test]
    // INVENTORY: pages.12.3
    fn page_spec_matches_nix_icon() {
        assert_eq!(spec("nix").icon, "nix-snowflake-symbolic");
    }

    #[test]
    // INVENTORY: pages.12.4
    fn page_spec_matches_nix_controls() {
        let paths: Vec<&str> = spec("nix")
            .controls
            .iter()
            .map(|control| control.path)
            .collect();
        assert_eq!(
            paths,
            [
                "nixpkgs.config.allowUnfree",
                "nix.settings.auto-optimise-store",
                "nix.gc.automatic",
                "nix.settings.max-jobs"
            ]
        );
    }

    #[test]
    // INVENTORY: pages.12.5
    fn page_spec_matches_nix_groups() {
        let groups: Vec<&str> = spec("nix")
            .controls
            .iter()
            .map(|control| control.group)
            .collect();
        assert_eq!(groups, ["Packages", "Store", "Garbage collection", "Build"]);
    }

    #[test]
    // INVENTORY: pages.12.7
    fn page_lookup_finds_nix() {
        assert_eq!(spec("nix").id, "nix");
    }

    #[test]
    // INVENTORY: pages.13.1
    fn page_spec_matches_compatibility_identity() {
        let page = spec("compatibility");
        assert_eq!(page.id, "compatibility");
        assert_eq!(page.title, "App compatibility");
        assert_eq!(page.kind, PageKind::Options);
    }

    #[test]
    // INVENTORY: pages.13.2
    fn page_spec_matches_compatibility_subtitle() {
        assert_eq!(
            spec("compatibility").subtitle,
            "Enable AppImage and Windows file support."
        );
    }

    #[test]
    // INVENTORY: pages.13.3
    fn page_spec_matches_compatibility_icon() {
        assert_eq!(spec("compatibility").icon, "application-x-executable");
    }

    #[test]
    // INVENTORY: pages.13.4
    fn page_spec_matches_compatibility_controls() {
        let page = spec("compatibility");
        let paths: Vec<&str> = page.controls.iter().map(|control| control.path).collect();
        assert_eq!(paths, ["ojuny.appimage.enable", "ojuny.raven.enable"]);
        let groups: Vec<&str> = page.controls.iter().map(|control| control.group).collect();
        assert_eq!(groups, ["AppImage", "Windows applications"]);
    }

    #[test]
    // INVENTORY: pages.13.6
    fn page_lookup_finds_compatibility() {
        assert_eq!(spec("compatibility").id, "compatibility");
    }

    #[test]
    // INVENTORY: pages.14.1
    fn page_spec_matches_patches_identity() {
        let page = spec("patches");
        assert_eq!(page.id, "patches");
        assert_eq!(page.title, "Patches");
        assert_eq!(page.kind, PageKind::Options);
    }

    #[test]
    // INVENTORY: pages.14.2
    fn page_spec_matches_patches_subtitle() {
        assert_eq!(
            spec("patches").subtitle,
            "Enable the patches included with the template."
        );
    }

    #[test]
    // INVENTORY: pages.14.3
    fn page_spec_matches_patches_icon() {
        assert_eq!(spec("patches").icon, "applications-system-symbolic");
    }

    #[test]
    // INVENTORY: pages.14.4
    fn page_spec_matches_patches_controls() {
        let paths: Vec<&str> = spec("patches")
            .controls
            .iter()
            .map(|control| control.path)
            .collect();
        assert_eq!(
            paths,
            [
                "ojuny.patches",
                "ojuny.patch.development.enable",
                "ojuny.patch.docker.enable",
                "ojuny.patch.flatpak.enable",
                "ojuny.patch.nixshell.enable",
                "ojuny.patch.remoteDesktop.enable",
                "ojuny.patch.virt.enable"
            ]
        );
    }

    #[test]
    // INVENTORY: pages.14.5
    fn page_spec_matches_patches_groups() {
        let groups: Vec<&str> = spec("patches")
            .controls
            .iter()
            .map(|control| control.group)
            .collect();
        assert_eq!(
            groups,
            [
                "Patches engine",
                "Patches",
                "Patches",
                "Patches",
                "Patches",
                "Patches",
                "Patches"
            ]
        );
    }

    #[test]
    // INVENTORY: pages.14.7
    fn control_paths_are_not_generated_values() {
        for page in PAGES {
            for control in page.controls {
                assert!(
                    !control.path.starts_with("desktop.ojuny.mango.rules.")
                        && !control.path.starts_with("ojuny.mango."),
                    "{} is a generated value, not an option: {}",
                    control.path,
                    page.id
                );
            }
        }
    }

    #[test]
    // INVENTORY: hardware.1.1
    fn page_spec_matches_hardware_profile() {
        let control = spec("hardware").controls[0];
        assert_eq!(control.path, "ojuny.hardware.profile");
        assert_eq!(control.group, "Hardware profile");
    }

    #[test]
    // INVENTORY: hardware.1.2
    fn page_spec_matches_hardware_gpu() {
        let control = spec("hardware").controls[1];
        assert_eq!(control.path, "ojuny.gpu");
        assert_eq!(control.group, "Graphics override");
    }

    #[test]
    // INVENTORY: hardware.1.4
    fn page_spec_matches_hardware_control_count() {
        assert_eq!(spec("hardware").controls.len(), 2);
    }
}
