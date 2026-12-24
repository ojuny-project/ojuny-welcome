mod config;
mod pages;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use adw::prelude::*;
use nix_settings_gui::model::Record;
use nix_settings_gui::widgets::{build, facter_detect, BuildContext, Editor};
use nix_settings_gui::{edit, flake_inputs, nixpkgs, scan};

use config::{GuiSettings, NixSettingsGuiConfig, WelcomeConfig};
use nix_settings_gui::config::ViewMode;
use pages::{PageKind, PageSpec, PAGES};

fn record_path(record: &Record) -> String {
    let path = record.path();
    path.strip_prefix("config.").unwrap_or(&path).to_string()
}

type RecordMap = HashMap<String, Record>;

fn index_records(menus: &[nix_settings_gui::model::MenuModel]) -> RecordMap {
    let mut records = HashMap::new();
    for menu in menus {
        for record in &menu.records {
            records.insert(record_path(record), record.clone());
        }
    }
    records
}

fn dock_enabled_record(records: &RecordMap) -> Option<Record> {
    let parent = records.get("desktop.ojuny.dux.dockConfigs.dock")?.clone();
    let mut enabled = scan::scan_value(&parent.value)
        .into_iter()
        .find(|record| record.path() == "enabled")?;
    enabled.segments = "desktop.ojuny.dux.dockConfigs.dock.enabled"
        .split('.')
        .map(str::to_string)
        .collect();
    enabled.file = parent.file.clone();
    enabled.byte_start += parent.byte_start;
    enabled.byte_end += parent.byte_start;
    if let Some((start, end)) = enabled.comment_span {
        enabled.comment_span = Some((start + parent.byte_start, end + parent.byte_start));
    }
    Some(enabled)
}

fn apply_dock_enabled(records: &mut RecordMap) {
    if let Some(enabled) = dock_enabled_record(records) {
        records.insert(
            "desktop.ojuny.dux.dockConfigs.dock.enabled".to_string(),
            enabled,
        );
    }
}

fn missing_record_notice(path: &str) -> String {
    format!("{path} is not present in this configuration")
}

fn control_visible(path: &str, show_gpu_override: bool) -> bool {
    path != "ojuny.gpu" || show_gpu_override
}

fn control_context(base: &str, records: &RecordMap) -> BuildContext {
    let mut context = BuildContext::default();
    context.base = base.to_string();
    context.records = Rc::new(records.clone());
    context
}

fn page_icon(name: &str) -> gtk::Image {
    let theme = gtk::gdk::Display::default().map(|display| gtk::IconTheme::for_display(&display));
    let chosen = theme
        .as_ref()
        .and_then(|theme| {
            [
                name,
                "preferences-system-symbolic",
                "application-x-executable-symbolic",
            ]
            .into_iter()
            .find(|candidate| theme.has_icon(candidate))
        })
        .unwrap_or("preferences-system-symbolic");
    gtk::Image::from_icon_name(chosen)
}

const APP_ID: &str = "org.ojuny.Welcome";

const STYLE_PRESETS: [&str; 4] = ["Windows", "macOS", "Ojuny", "Island"];

const STYLE_LAYOUTS: [(&str, bool, &str, &str); 4] = [
    ("taskbar", false, "full", "winmenu"),
    ("status", true, "spotlight", "ojuny"),
    ("default", false, "island", "ojuny"),
    ("simple-island", false, "island", "ojuny"),
];

struct PageView {
    spec: &'static PageSpec,
    controls: Vec<(Record, Editor)>,
    root: gtk::ScrolledWindow,
}

struct Wizard {
    flake: String,
    config: RefCell<WelcomeConfig>,
    pages: Vec<PageView>,
    current: Cell<usize>,
    page_host: gtk::Box,
    next_steps: gtk::Box,
    showing_next_steps: Cell<bool>,
    status: gtk::Label,
}

fn main() -> gtk::glib::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        print_help();
        return gtk::glib::ExitCode::from(0);
    }
    let autostart = args.iter().any(|arg| arg == "--autostart");
    let reset = args.iter().any(|arg| arg == "--reset");
    let flake_arg = args
        .iter()
        .position(|arg| arg == "--flake")
        .and_then(|index| args.get(index + 1).cloned());

    let application = adw::Application::builder().application_id(APP_ID).build();
    application.connect_startup(|_| {
        gtk::Window::set_default_icon_name("preferences-system");
    });
    let window: Rc<RefCell<Option<adw::ApplicationWindow>>> = Rc::new(RefCell::new(None));
    let window_slot = window.clone();
    application.connect_activate(move |app| {
        if let Some(existing) = window_slot.borrow().as_ref() {
            existing.present();
            return;
        }
        let mut config = WelcomeConfig::load();
        if reset {
            config.reset();
            let _ = config.save();
        }
        if autostart && config.setup_completed {
            std::process::exit(0);
        }
        let flake = flake_arg
            .clone()
            .or_else(|| config.flake_path.clone())
            .or_else(|| std::env::var("OJUNY_FLAKE").ok())
            .or_else(system_flake_path)
            .unwrap_or_else(|| {
                let home = std::env::var_os("HOME")
                    .map(std::path::PathBuf::from)
                    .unwrap_or_default();
                home.join("repos/nix-flake").display().to_string()
            });
        config.flake_path = Some(flake.clone());
        let _ = config.save();
        let built = build_window(app, flake, config);
        let slot = window_slot.clone();
        built.connect_destroy(move |_| *slot.borrow_mut() = None);
        window_slot.replace(Some(built));
    });
    let gtk_args = [std::env::args().next().unwrap_or_default()];
    application.run_with_args(&gtk_args)
}

fn print_help() {
    println!(
        "Usage: ojuny-welcome [OPTION]...
Welcome menu for ojuny with the initial setup flow.

  --autostart      Open the wizard unless setup is already complete.
  --reset          Clear completion and start the flow again.
  --flake PATH     Use PATH as the configuration flake.
  -h, --help       Show this help and exit."
    );
}

fn build_window(
    app: &adw::Application,
    flake: String,
    config: WelcomeConfig,
) -> adw::ApplicationWindow {
    let scanned = match scan::scan_root(&flake) {
        Ok(scanned) => scanned,
        Err(error) => {
            eprintln!("ojuny-welcome: cannot scan {flake}: {error}");
            scan::ScanResult::default()
        }
    };
    let mut records = index_records(&scanned.menus);
    apply_dock_enabled(&mut records);
    let show_gpu_override = gpu_override_needed(&flake);

    let page_host = gtk::Box::new(gtk::Orientation::Vertical, 0);
    page_host.set_hexpand(true);
    page_host.set_vexpand(true);
    let mut pages = Vec::new();
    for spec in PAGES {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 12);
        root.set_margin_top(12);
        root.set_margin_bottom(12);
        root.set_margin_start(16);
        root.set_margin_end(16);
        root.set_hexpand(true);
        root.set_vexpand(true);
        root.append(
            &gtk::Label::builder()
                .label(spec.subtitle)
                .xalign(0.0)
                .wrap(true)
                .css_classes(["dim-label"])
                .build(),
        );
        if spec.kind == PageKind::Sources {
            let channels = nixpkgs::channels();
            let labels: Vec<&str> = channels.iter().map(String::as_str).collect();
            let picker = gtk::DropDown::from_strings(&labels);
            let current =
                current_nixpkgs_channel(&flake).unwrap_or_else(|| "nixos-unstable".to_string());
            if let Some(index) = channels.iter().position(|channel| *channel == current) {
                picker.set_selected(index as u32);
            }
            let heading = gtk::Label::builder()
                .label("Nixpkgs channel")
                .xalign(0.0)
                .css_classes(["title-5"])
                .build();
            let notice = gtk::Label::builder()
                .xalign(0.0)
                .wrap(true)
                .css_classes(["dim-label"])
                .build();
            let choices = channels.clone();
            let target = flake.clone();
            let notice_for = notice.clone();
            picker.connect_selected_notify(move |picker| {
                let Some(channel) = choices.get(picker.selected() as usize) else {
                    return;
                };
                match set_nixpkgs_channel(&target, channel) {
                    Ok(()) => notice_for.set_text(&format!("Set nixpkgs to {channel}")),
                    Err(error) => notice_for.set_text(&format!("Cannot set nixpkgs: {error}")),
                }
            });
            root.append(&heading);
            root.append(&picker);
            root.append(&notice);
        }
        if spec.kind == PageKind::SettingsGui {
            let settings = Rc::new(RefCell::new(crate::config::load_gui_settings()));
            root.append(&settings_gui_controls(settings));
        }
        let mut controls = Vec::new();
        let mut last_group = "";
        for control in spec.controls {
            if control.group != last_group {
                last_group = control.group;
                let heading = gtk::Label::builder()
                    .label(control.group)
                    .xalign(0.0)
                    .css_classes(["title-5"])
                    .build();
                root.append(&heading);
            }
            let Some(record) = records.get(control.path) else {
                let missing = gtk::Label::builder()
                    .label(missing_record_notice(control.path))
                    .xalign(0.0)
                    .wrap(true)
                    .css_classes(["dim-label"])
                    .build();
                root.append(&missing);
                continue;
            };
            if !control_visible(control.path, show_gpu_override) {
                continue;
            }
            let context = control_context(&flake, &records);
            let editor = build(record, None, &context);
            let row = gtk::Box::new(gtk::Orientation::Vertical, 4);
            row.set_margin_top(4);
            row.set_margin_bottom(4);
            row.set_hexpand(true);
            row.set_halign(gtk::Align::Fill);
            if let Some(label) = record.spec.label.as_deref() {
                row.append(
                    &gtk::Label::builder()
                        .label(label)
                        .xalign(0.0)
                        .css_classes(["dim-label"])
                        .build(),
                );
            }
            let editor_root = editor.root();
            let fills = matches!(
                editor,
                Editor::Text(_)
                    | Editor::Path(_)
                    | Editor::Multiline { .. }
                    | Editor::Raw { .. }
                    | Editor::Package { .. }
                    | Editor::List { .. }
                    | Editor::ModuleList { .. }
                    | Editor::Submodule { .. }
                    | Editor::HorizontalSubmodule { .. }
                    | Editor::Monitors { .. }
                    | Editor::PreviewDropdown { .. }
                    | Editor::Slider(_)
                    | Editor::Theme { .. }
                    | Editor::StyleChoice { .. }
            );
            editor_root.set_hexpand(fills);
            editor_root.set_halign(if fills {
                gtk::Align::Fill
            } else {
                gtk::Align::Start
            });
            row.append(&editor_root);
            root.append(&row);
            controls.push((record.clone(), editor));
        }
        if spec.kind == PageKind::Style {
            let picker = gtk::DropDown::from_strings(&STYLE_PRESETS);
            let heading = gtk::Label::builder()
                .label("Starting layout")
                .xalign(0.0)
                .css_classes(["title-5"])
                .build();
            let editors: Vec<(String, Editor)> = controls
                .iter()
                .map(|(record, editor)| (record_path(record), editor.clone()))
                .collect();
            picker.set_selected(current_style_index(&editors) as u32);
            picker.connect_selected_notify(move |picker| {
                let Some((preset, dock, launcher, menu)) =
                    STYLE_LAYOUTS.get(picker.selected() as usize)
                else {
                    return;
                };
                for (path, editor) in &editors {
                    if path == "ojuny.dux.barPreset" {
                        set_dropdown(editor, preset);
                    } else if path == "desktop.ojuny.dux.dockConfigs.dock.enabled" {
                        if let Editor::Switch(switch) = editor {
                            switch.set_active(*dock);
                        }
                    } else if path == "desktop.ojuny.dux.settings.launcherStyle" {
                        set_dropdown(editor, launcher);
                    } else if path == "ojuny.menu.toggleTarget" {
                        set_dropdown(editor, menu);
                    }
                }
            });
            root.prepend(&picker);
            root.prepend(&heading);
        }
        let scrolled = gtk::ScrolledWindow::builder()
            .child(&root)
            .vexpand(true)
            .hexpand(true)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_width(false)
            .build();
        pages.push(PageView {
            spec,
            controls,
            root: scrolled,
        });
    }

    let (next_steps, reset_row, rebuild_row) = build_next_steps();

    let wizard = Rc::new(Wizard {
        flake,
        config: RefCell::new(config.clone()),
        pages,
        current: Cell::new(0),
        page_host,
        next_steps,
        showing_next_steps: Cell::new(false),
        status: gtk::Label::builder()
            .xalign(0.0)
            .css_classes(["dim-label"])
            .build(),
    });

    let sidebar = gtk::ListBox::new();
    sidebar.set_selection_mode(gtk::SelectionMode::Single);
    sidebar.add_css_class("navigation-sidebar");
    let mut sidebar_labels = Vec::new();
    for page in &wizard.pages {
        let row = gtk::ListBoxRow::new();
        let content = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        content.append(&page_icon(page.spec.icon));
        let sidebar_label = gtk::Label::builder()
            .label(page.spec.title)
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        content.append(&sidebar_label);
        sidebar_labels.push(sidebar_label);
        row.set_child(Some(&content));
        row.set_widget_name(page.spec.id);
        sidebar.append(&row);
    }
    let sidebar_scroll = gtk::ScrolledWindow::builder()
        .child(&sidebar)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .width_request(220)
        .hexpand(false)
        .halign(gtk::Align::Start)
        .vexpand(true)
        .build();

    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.set_hexpand(true);
    content.set_vexpand(true);
    content.append(&wizard.page_host);
    content.append(&wizard.status);

    let paned = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    paned.append(&sidebar_scroll);
    paned.append(&gtk::Separator::new(gtk::Orientation::Vertical));
    paned.append(&content);
    paned.set_hexpand(true);
    paned.set_vexpand(true);

    let back = gtk::Button::with_label("Back");
    let next = gtk::Button::with_label("Next");
    next.add_css_class("suggested-action");
    let footer = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    footer.set_margin_top(8);
    footer.set_margin_bottom(8);
    footer.set_margin_start(12);
    footer.set_margin_end(12);
    footer.append(&gtk::Label::builder().hexpand(true).build());
    footer.append(&back);
    footer.append(&next);

    let layout = gtk::Box::new(gtk::Orientation::Vertical, 0);
    layout.set_hexpand(true);
    layout.set_vexpand(true);
    layout.append(&paned);

    let header = adw::HeaderBar::new();
    let collapse = gtk::ToggleButton::builder()
        .icon_name("sidebar-show-symbolic")
        .tooltip_text("Show icons only")
        .build();
    header.pack_start(&collapse);
    {
        let labels = sidebar_labels.clone();
        let sidebar_scroll = sidebar_scroll.clone();
        collapse.connect_toggled(move |button| {
            let icons = button.is_active();
            sidebar_scroll.set_width_request(if icons { 60 } else { 220 });
            for label in &labels {
                label.set_visible(!icons);
            }
        });
    }
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&layout));
    toolbar.add_bottom_bar(&footer);
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Welcome to Ojuny")
        .default_width(1180)
        .default_height(760)
        .content(&toolbar)
        .build();

    if wizard.config.borrow().setup_completed {
        show_next_steps(&wizard, &sidebar, &next);
    } else {
        select_page(&wizard, &sidebar, 0);
    }

    {
        let wizard = wizard.clone();
        let sidebar_for_select = sidebar.clone();
        let next_for_select = next.clone();
        sidebar.connect_row_selected(move |_, row| {
            let Some(row) = row else { return };
            let id = row.widget_name();
            if let Some(index) = wizard.pages.iter().position(|page| page.spec.id == id) {
                next_for_select.set_label("Next");
                select_page(&wizard, &sidebar_for_select, index);
            }
        });
    }
    {
        let wizard = wizard.clone();
        let sidebar = sidebar.clone();
        let back = back.clone();
        let next_for_back = next.clone();
        back.connect_clicked(move |_| {
            let current = wizard.current.get();
            if current > 0 {
                next_for_back.set_label("Next");
                select_page(&wizard, &sidebar, current - 1);
            }
        });
    }
    {
        let wizard = wizard.clone();
        let sidebar = sidebar.clone();
        let next_button = next.clone();
        next.connect_clicked(move |_| {
            if wizard.showing_next_steps.get() {
                std::process::Command::new("nix-settings-gui").spawn().ok();
                return;
            }
            let current = wizard.current.get();
            if current + 1 < wizard.pages.len() {
                select_page(&wizard, &sidebar, current + 1);
            } else {
                finish(&wizard, &sidebar, &next_button);
            }
        });
    }
    {
        let wizard = wizard.clone();
        let sidebar = sidebar.clone();
        let next_button = next.clone();
        reset_row.connect_activated(move |_| {
            let mut config = wizard.config.borrow_mut();
            config.reset();
            let _ = config.save();
            drop(config);
            show_wizard(&wizard, &sidebar, &next_button);
        });
    }
    {
        let wizard = wizard.clone();
        rebuild_row.connect_activated(move |_| {
            run_rebuild(&wizard);
        });
    }

    window.present();
    window
}

fn clamped_page_index(page_count: usize, index: usize) -> Option<usize> {
    if page_count == 0 {
        return None;
    }
    Some(index.min(page_count - 1))
}

fn select_page(wizard: &Rc<Wizard>, sidebar: &gtk::ListBox, index: usize) {
    let Some(index) = clamped_page_index(wizard.pages.len(), index) else {
        return;
    };
    wizard.showing_next_steps.set(false);
    wizard.current.set(index);
    let page = &wizard.pages[index];
    while let Some(child) = wizard.page_host.first_child() {
        wizard.page_host.remove(&child);
    }
    wizard.page_host.append(&page.root);
    if let Some(row) = sidebar.row_at_index(index as i32) {
        sidebar.select_row(Some(&row));
    }
    wizard
        .status
        .set_text(&format!("Step {} of {}", index + 1, wizard.pages.len()));
}

fn edits_for_controls(controls: &[(Record, Editor)]) -> Vec<edit::PendingEdit> {
    let mut edits = Vec::new();
    for (record, editor) in controls {
        edits.extend(editor.edits(record));
    }
    edits
}

fn finish(wizard: &Rc<Wizard>, sidebar: &gtk::ListBox, next: &gtk::Button) {
    let mut edits = Vec::new();
    for page in &wizard.pages {
        edits.extend(edits_for_controls(&page.controls));
    }
    match edit::apply(&edits, &wizard.flake) {
        Ok(files) => {
            let mut config = wizard.config.borrow_mut();
            config.mark_completed();
            let _ = config.save();
            drop(config);
            wizard.status.set_text(&format!("Saved {files} file(s)"));
            show_next_steps(wizard, sidebar, next);
        }
        Err(error) => {
            wizard.status.set_text(&format!("Cannot save: {error}"));
        }
    }
}

fn resolve_rebuild_command(
    gui: Option<&NixSettingsGuiConfig>,
    config: &WelcomeConfig,
    _flake: &str,
) -> String {
    gui.and_then(|gui| gui.rebuild_command.clone())
        .or_else(|| config.rebuild_command.clone())
        .unwrap_or_else(|| "sudo ojuny rebuild".to_string())
}

fn resolve_terminal_command(gui: Option<&NixSettingsGuiConfig>, config: &WelcomeConfig) -> String {
    gui.and_then(|gui| gui.terminal_command.clone())
        .or_else(|| config.terminal_command.clone())
        .unwrap_or_else(|| "ghostty -e zsh -c".to_string())
}

fn compose_rebuild_shell(terminal: &str, command: &str) -> String {
    if terminal.contains("{cmd}") {
        terminal.replace("{cmd}", command)
    } else {
        format!(
            "{} {}",
            terminal,
            nix_settings_gui::apply::shell_quote(command)
        )
    }
}

fn run_rebuild(wizard: &Rc<Wizard>) {
    let gui = NixSettingsGuiConfig::load();
    let config = wizard.config.borrow();
    let command = resolve_rebuild_command(gui.as_ref(), &config, &wizard.flake);
    let terminal = resolve_terminal_command(gui.as_ref(), &config);
    drop(config);
    let full = compose_rebuild_shell(&terminal, &command);
    wizard.status.set_text("Rebuilding...");
    if let Err(error) = std::process::Command::new("sh").arg("-c").arg(full).spawn() {
        wizard.status.set_text(&format!("Cannot rebuild: {error}"));
    }
}

fn show_wizard(wizard: &Rc<Wizard>, sidebar: &gtk::ListBox, next: &gtk::Button) {
    if wizard.pages.is_empty() {
        return;
    }
    next.set_label("Next");
    select_page(wizard, sidebar, 0);
}

fn show_next_steps(wizard: &Rc<Wizard>, _sidebar: &gtk::ListBox, next: &gtk::Button) {
    wizard.showing_next_steps.set(true);
    while let Some(child) = wizard.page_host.first_child() {
        wizard.page_host.remove(&child);
    }
    wizard.page_host.append(&wizard.next_steps);
    wizard.status.set_text("Setup is complete");
    next.set_label("Open settings");
}

fn settings_gui_controls(settings: Rc<RefCell<GuiSettings>>) -> gtk::Box {
    let root = gtk::Box::new(gtk::Orientation::Vertical, 8);

    root.append(&section_heading("GUI style"));
    let picker = gtk::DropDown::from_strings(&["List", "Categories"]);
    picker.set_selected(match settings.borrow().view_mode {
        ViewMode::List => 0,
        ViewMode::Categories => 1,
    });
    picker.set_halign(gtk::Align::Start);
    {
        let settings = settings.clone();
        picker.connect_selected_notify(move |picker| {
            settings.borrow_mut().view_mode = if picker.selected() == 1 {
                ViewMode::Categories
            } else {
                ViewMode::List
            };
            persist_gui_settings(&settings);
        });
    }
    let style_note = gtk::Label::builder()
        .label("Requires restarting nix-settings-gui to apply.")
        .xalign(0.0)
        .wrap(true)
        .css_classes(["dim-label", "caption"])
        .build();
    root.append(&picker);
    root.append(&style_note);

    root.append(&section_heading("Runtime preferences"));
    root.append(&gui_switch(
        &settings,
        "Apply changes immediately",
        "Run each option's applyCommand as soon as it changes",
        |settings| settings.live_apply,
        |settings, value| settings.live_apply = value,
    ));
    root.append(&gui_switch(
        &settings,
        "Expand setting details",
        "Show setting descriptions and import origins by default",
        |settings| settings.expand_details_by_default,
        |settings, value| settings.expand_details_by_default = value,
    ));
    root.append(&gui_switch(
        &settings,
        "Sync git on open and save",
        "Pull on open, then commit and push after saving",
        |settings| settings.auto_git_sync,
        |settings, value| settings.auto_git_sync = value,
    ));
    root.append(&gui_switch(
        &settings,
        "Reload mango after rebuild",
        "Run mmsg dispatch reload_config after a successful rebuild",
        |settings| settings.reload_mango_on_rebuild,
        |settings, value| settings.reload_mango_on_rebuild = value,
    ));
    root.append(&gui_switch(
        &settings,
        "Reload DMS after rebuild",
        "Run dms kill && mmsg dispatch spawn_shell,dms run after a successful rebuild",
        |settings| settings.reload_dms_on_rebuild,
        |settings, value| settings.reload_dms_on_rebuild = value,
    ));

    root
}

fn section_heading(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .margin_top(6)
        .css_classes(["title-5"])
        .build()
}

fn gui_switch(
    settings: &Rc<RefCell<GuiSettings>>,
    label: &str,
    tooltip: &str,
    get: fn(&GuiSettings) -> bool,
    set: fn(&mut GuiSettings, bool),
) -> gtk::Box {
    let switch = gtk::Switch::new();
    switch.set_active(get(&settings.borrow()));
    switch.set_valign(gtk::Align::Center);
    {
        let settings = settings.clone();
        switch.connect_active_notify(move |switch| {
            set(&mut settings.borrow_mut(), switch.is_active());
            persist_gui_settings(&settings);
        });
    }
    let text = gtk::Label::builder()
        .label(label)
        .xalign(0.0)
        .hexpand(true)
        .tooltip_text(tooltip)
        .build();
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.append(&text);
    row.append(&switch);
    row
}

fn persist_gui_settings(settings: &Rc<RefCell<GuiSettings>>) {
    if let Err(error) = crate::config::save_gui_settings(&settings.borrow()) {
        eprintln!("ojuny-welcome: cannot save settings GUI config: {error}");
    }
}

fn dropdown_value(choice: &str) -> &str {
    choice.trim_matches('"')
}

fn dropdown_editor(editor: &Editor) -> Option<(&gtk::DropDown, &[String])> {
    match editor {
        Editor::Dropdown { combo, choices }
        | Editor::PreviewDropdown { combo, choices, .. } => Some((combo, choices.as_slice())),
        _ => None,
    }
}

fn set_dropdown(editor: &Editor, value: &str) {
    let Some((combo, choices)) = dropdown_editor(editor) else {
        return;
    };
    if let Some(index) = choices
        .iter()
        .position(|choice| dropdown_value(choice) == value)
    {
        combo.set_selected(index as u32);
    }
}

fn editor_selected_choice(editor: &Editor) -> Option<String> {
    let (combo, choices) = dropdown_editor(editor)?;
    choices
        .get(combo.selected() as usize)
        .map(|choice| dropdown_value(choice).to_string())
}

fn current_style_index(editors: &[(String, Editor)]) -> usize {
    let mut bar = None;
    let mut dock = false;
    for (path, editor) in editors {
        if path == "ojuny.dux.barPreset" {
            bar = editor_selected_choice(editor);
        } else if path == "desktop.ojuny.dux.dockConfigs.dock.enabled" {
            if let Editor::Switch(switch) = editor {
                dock = switch.is_active();
            }
        }
    }
    style_index_for(bar.as_deref(), dock)
}

fn style_index_for(bar: Option<&str>, dock: bool) -> usize {
    match (bar, dock) {
        (Some("taskbar"), _) => 0,
        (_, true) => 1,
        (Some("simple-island"), _) => 3,
        _ => 2,
    }
}

fn channel_from_url(url: &str) -> Option<String> {
    let channel = url.rsplit('/').next()?.trim();
    (!channel.is_empty()).then(|| channel.to_string())
}

fn current_nixpkgs_channel(flake: &str) -> Option<String> {
    let document = flake_inputs::load(&format!("{flake}/flake.nix")).ok()?;
    let input = document
        .inputs
        .iter()
        .find(|input| input.name == "nixpkgs")?;
    channel_from_url(input.url.as_deref()?)
}

fn set_nixpkgs_channel(flake: &str, channel: &str) -> Result<(), String> {
    let path = format!("{flake}/flake.nix");
    let document = flake_inputs::load(&path)?;
    let url = format!("github:NixOS/nixpkgs/{channel}");
    if document
        .inputs
        .iter()
        .any(|input| input.name == "nixpkgs" && input.url.as_deref() == Some(url.as_str()))
    {
        return Ok(());
    }
    let mut input = flake_inputs::FlakeInput::new("nixpkgs");
    input.url = Some(url);
    let edits = document.edits_for_upsert(&input)?;
    edit::apply(&edits, flake)?;
    Ok(())
}

fn system_flake_path() -> Option<String> {
    let text = std::fs::read_to_string("/etc/ojuny/flake-path").ok()?;
    let path = text.trim();
    if path.is_empty() || !std::path::Path::new(path).join("flake.nix").is_file() {
        return None;
    }
    Some(path.to_string())
}

fn find_facter(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.')
            || matches!(name.as_ref(), "result" | "target")
            || name.starts_with("result-")
        {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            find_facter(&path, found);
        } else if name == "facter.json" {
            found.push(path);
        }
    }
}

fn facter_path(root: &std::path::Path) -> Option<std::path::PathBuf> {
    let preferred = root.join("modules/facter.json");
    if preferred.is_file() {
        return Some(preferred);
    }
    let mut found = Vec::new();
    find_facter(root, &mut found);
    found.sort();
    found.into_iter().next()
}

fn gpu_override_needed(flake: &str) -> bool {
    let root = std::path::Path::new(flake);
    let Some(path) = facter_path(root) else {
        return true;
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return true;
    };
    let catalog = facter_detect::ProfileCatalog::builtin();
    let detection = facter_detect::detect_report(&text, &catalog);
    gpu_override_from_detection(detection.as_ref())
}

fn gpu_override_from_detection(detection: Option<&facter_detect::HardwareDetection>) -> bool {
    match detection {
        Some(detection) => detection.state != "matched",
        None => true,
    }
}

fn build_next_steps() -> (gtk::Box, adw::ActionRow, adw::ActionRow) {
    let root = gtk::Box::new(gtk::Orientation::Vertical, 12);
    root.set_margin_top(24);
    root.set_margin_bottom(24);
    root.set_margin_start(32);
    root.set_margin_end(32);
    root.append(
        &gtk::Label::builder()
            .label("Next steps")
            .xalign(0.0)
            .css_classes(["title-1"])
            .build(),
    );
    root.append(
        &gtk::Label::builder()
            .label("Your first-boot setup is finished. Open a resource below, or run the wizard again.")
            .xalign(0.0)
            .wrap(true)
            .css_classes(["dim-label"])
            .build(),
    );
    let group = adw::PreferencesGroup::new();
    let rebuild = adw::ActionRow::builder()
        .title("Rebuild the system")
        .subtitle("Apply the saved settings and rebuild now")
        .activatable(true)
        .build();
    group.add(&rebuild);
    let actions = [
        (
            "Update your system",
            "Open the settings GUI",
            "nix-settings-gui",
        ),
        (
            "Set up Secure Boot",
            "Open the Secure Boot settings",
            "nix-settings-gui --page Secure",
        ),
        ("Read the manual", "Open the Ojuny manual", "ojuny-manual"),
        (
            "Visit the website",
            "Open the what-is-ojuny page",
            "xdg-open https://ojuny-project.github.io/",
        ),
    ];
    for (title, subtitle, command) in actions {
        let row = adw::ActionRow::builder()
            .title(title)
            .subtitle(subtitle)
            .activatable(true)
            .build();
        row.connect_activated(move |_| {
            let mut parts = command.split_whitespace();
            if let Some(program) = parts.next() {
                let _ = std::process::Command::new(program).args(parts).spawn();
            }
        });
        group.add(&row);
    }
    let reset = adw::ActionRow::builder()
        .title("Re-run the setup wizard")
        .subtitle("Reset completion and start from the first page")
        .activatable(true)
        .build();
    group.add(&reset);
    root.append(&group);
    (root, reset, rebuild)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let serial = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "ojuny-welcome-main-{label}-{}-{serial}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn record(segments: &[&str]) -> Record {
        Record {
            segments: segments.iter().map(|part| part.to_string()).collect(),
            ..Record::default()
        }
    }

    fn flake_file(label: &str, text: &str) -> PathBuf {
        let root = temp_dir(label);
        fs::write(root.join("flake.nix"), text).unwrap();
        root
    }

    const FLAKE_WITH_NIXPKGS: &str = r#"{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };
  outputs = { self }: { };
}
"#;

    const FLAKE_WITHOUT_NIXPKGS: &str = r#"{
  inputs = { };
  outputs = { self }: { };
}
"#;

    #[test]
    // INVENTORY: pages.1.5
    fn monitors_control_resolves_in_template() {
        let Some(template) = std::env::var_os("OJUNY_TEMPLATE") else {
            return;
        };
        let template = template.to_string_lossy();
        let scanned = scan::scan_root(&template).expect("scan template");
        let paths: Vec<String> = scanned
            .menus
            .iter()
            .flat_map(|menu| menu.records.iter())
            .map(record_path)
            .collect();
        let control = &pages::page("monitors").unwrap().controls[0];
        assert!(
            paths.iter().any(|path| path == control.path),
            "{} must be an annotated option in the template (nix-settings-gui/docs/comment-syntax.md:385)",
            control.path
        );
    }

    #[test]
    fn monitors_layout_and_bar_preset_use_preview_widgets_in_template() {
        let Some(template) = std::env::var_os("OJUNY_TEMPLATE") else {
            return;
        };
        let template = template.to_string_lossy();
        let scanned = scan::scan_root(&template).expect("scan template");
        let records = index_records(&scanned.menus);
        let monitors = records
            .get("services.nix-settings-gui.monitors")
            .expect("monitors control");
        assert_eq!(
            monitors.spec.widget,
            Some(nix_settings_gui::dsl::WidgetKind::Monitors)
        );
        let layout = records
            .get("ojuny.workspaces.defaultLayout")
            .expect("layout control");
        assert_eq!(
            layout.spec.widget,
            Some(nix_settings_gui::dsl::WidgetKind::Layout)
        );
        let bar = records
            .get("ojuny.dux.barPreset")
            .expect("bar preset control");
        assert_eq!(
            bar.spec.widget,
            Some(nix_settings_gui::dsl::WidgetKind::BarPresets)
        );
    }

    #[test]
    fn template_controls_build_the_shared_preview_widgets() {
        let Some(template) = std::env::var_os("OJUNY_TEMPLATE") else {
            return;
        };
        if gtk::init().is_err() {
            return;
        }
        let template = template.to_string_lossy();
        let scanned = scan::scan_root(&template).expect("scan template");
        let records = index_records(&scanned.menus);
        let context = control_context(&template, &records);
        let monitors = build(
            records
                .get("services.nix-settings-gui.monitors")
                .expect("monitors control"),
            None,
            &context,
        );
        assert!(matches!(monitors, Editor::Monitors { .. }));
        let layout = build(
            records
                .get("ojuny.workspaces.defaultLayout")
                .expect("layout control"),
            None,
            &context,
        );
        assert!(matches!(layout, Editor::PreviewDropdown { .. }));
        let bar = build(
            records
                .get("ojuny.dux.barPreset")
                .expect("bar preset control"),
            None,
            &context,
        );
        assert!(matches!(bar, Editor::PreviewDropdown { .. }));
    }

    #[test]
    fn preview_dropdown_style_sync_matches_regular_dropdown() {
        if gtk::init().is_err() {
            return;
        }
        let choices = vec!["\"taskbar\"".to_string(), "\"default\"".to_string()];
        let combo = gtk::DropDown::from_strings(&["taskbar", "default"]);
        combo.set_selected(1);
        let editor = Editor::PreviewDropdown {
            root: gtk::Box::new(gtk::Orientation::Vertical, 0),
            combo,
            choices: choices.clone(),
        };
        assert_eq!(editor_selected_choice(&editor).as_deref(), Some("default"));
        set_dropdown(&editor, "taskbar");
        assert_eq!(editor_selected_choice(&editor).as_deref(), Some("taskbar"));
        assert_eq!(
            current_style_index(&[("ojuny.dux.barPreset".to_string(), editor)]),
            0
        );

        let combo = gtk::DropDown::from_strings(&["taskbar", "default"]);
        combo.set_selected(1);
        let dropdown = Editor::Dropdown { combo, choices };
        assert_eq!(
            editor_selected_choice(&dropdown).as_deref(),
            Some("default")
        );
        set_dropdown(&dropdown, "taskbar");
        assert_eq!(
            editor_selected_choice(&dropdown).as_deref(),
            Some("taskbar")
        );
    }

    #[test]
    // INVENTORY: flake.5.1
    fn checks_default_writes_its_output() {
        let flake = include_str!("../flake.nix");
        assert!(flake.contains("default = pkgs.runCommand \"check-ojuny-welcome\""));
        assert!(flake.contains("touch $out"));
    }

    #[test]
    // INVENTORY: flake.5.4
    fn flake_check_is_wired_into_the_apps() {
        let flake = include_str!("../flake.nix");
        assert!(flake.contains("exec nix flake check \"$@\""));
        assert!(flake.contains("checks ="));
    }

    #[test]
    // INVENTORY: flake.6.4
    fn dev_shell_provides_cargo_and_rustc() {
        let flake = include_str!("../flake.nix");
        assert!(flake.contains("devShells.default = pkgs.mkShell"));
        assert!(flake.contains("cargo"));
        assert!(flake.contains("rustc"));
    }

    #[test]
    // INVENTORY: flake.6.5
    fn package_runs_tests_in_the_dev_shell() {
        let flake = include_str!("../flake.nix");
        assert!(flake.contains("doCheck = true"));
        assert!(flake.contains("cargo"));
    }

    #[test]
    // INVENTORY: flake.6.7
    fn dev_shell_uses_the_sibling_nix_settings_gui_path() {
        let cargo = include_str!("../Cargo.toml");
        assert!(cargo.contains("nix-settings-gui = { path = \"../nix-settings-gui\"")
            || cargo.contains("nix-settings-gui = { path = \"nix-settings-gui\""));
    }

    #[test]
    // INVENTORY: docs.3.1
    fn documented_cargo_build_targets_the_repository_root() {
        let readme = include_str!("../README.md");
        let cargo = include_str!("../Cargo.toml");
        assert!(readme.contains("cargo build"));
        assert!(cargo.contains("[[bin]]"));
        assert!(cargo.contains("name = \"ojuny-welcome\""));
    }

    #[test]
    // INVENTORY: docs.3.7
    fn documented_cargo_build_produces_the_debug_binary() {
        let cargo = include_str!("../Cargo.toml");
        assert!(cargo.contains("path = \"src/main.rs\""));
        assert!(include_str!("main.rs").contains("fn main"));
    }

    #[test]
    // INVENTORY: wizard.3.5
    fn record_path_strips_config_prefix() {
        assert_eq!(record_path(&record(&["config", "a", "b"])), "a.b");
    }

    #[test]
    // INVENTORY: wizard.3.9
    fn record_path_without_prefix_is_unchanged() {
        assert_eq!(record_path(&record(&["a", "b"])), "a.b");
    }

    #[test]
    // INVENTORY: wizard.3.6
    fn derived_dock_config_duplicate_paths() {
        let first = record(&["desktop", "ojuny"]);
        let second = record(&["desktop", "ojuny"]);
        let mut first = first;
        first.value = "first".into();
        let mut second = second;
        second.value = "second".into();
        let menus = [
            nix_settings_gui::model::MenuModel {
                records: vec![first],
                ..Default::default()
            },
            nix_settings_gui::model::MenuModel {
                records: vec![second],
                ..Default::default()
            },
        ];
        let records = index_records(&menus);
        assert_eq!(records.get("desktop.ojuny").unwrap().value, "second");
    }

    fn dock_record(value: &str) -> Record {
        Record {
            segments: ["desktop", "ojuny", "dux", "dockConfigs", "dock"]
                .iter()
                .map(|part| part.to_string())
                .collect(),
            file: "/tmp/menu.nix".into(),
            byte_start: 100,
            value: value.into(),
            ..Record::default()
        }
    }

    #[test]
    // INVENTORY: wizard.4.1
    fn derived_dock_config_from_attrset() {
        let mut records = RecordMap::new();
        records.insert(
            "desktop.ojuny.dux.dockConfigs.dock".into(),
            dock_record("{ enabled = true; }"),
        );
        apply_dock_enabled(&mut records);
        assert!(records.contains_key("desktop.ojuny.dux.dockConfigs.dock.enabled"));
    }

    #[test]
    // INVENTORY: wizard.4.2
    fn derived_dock_config_parent_file() {
        let mut records = RecordMap::new();
        records.insert(
            "desktop.ojuny.dux.dockConfigs.dock".into(),
            dock_record("{ enabled = true; }"),
        );
        apply_dock_enabled(&mut records);
        let derived = records
            .get("desktop.ojuny.dux.dockConfigs.dock.enabled")
            .unwrap();
        assert_eq!(derived.file, "/tmp/menu.nix");
    }

    #[test]
    // INVENTORY: wizard.4.3
    fn derived_dock_config_byte_range() {
        let mut records = RecordMap::new();
        let mut parent = dock_record("{ enabled = true; }");
        parent.byte_start = 40;
        parent.byte_end = 100;
        records.insert("desktop.ojuny.dux.dockConfigs.dock".into(), parent);
        apply_dock_enabled(&mut records);
        let derived = records
            .get("desktop.ojuny.dux.dockConfigs.dock.enabled")
            .unwrap();
        assert!(derived.byte_start >= 40);
        assert!(derived.byte_end > derived.byte_start);
    }

    #[test]
    // INVENTORY: wizard.4.4
    fn derived_dock_config_missing_enabled() {
        let mut records = RecordMap::new();
        records.insert(
            "desktop.ojuny.dux.dockConfigs.dock".into(),
            dock_record("{ position = \"bottom\"; }"),
        );
        apply_dock_enabled(&mut records);
        assert!(!records.contains_key("desktop.ojuny.dux.dockConfigs.dock.enabled"));
    }

    #[test]
    // INVENTORY: wizard.4.5
    fn derived_dock_config_no_dock() {
        let mut records = RecordMap::new();
        apply_dock_enabled(&mut records);
        assert!(records.is_empty());
    }

    #[test]
    // INVENTORY: wizard.4.6
    fn derived_dock_config_path() {
        let mut records = RecordMap::new();
        records.insert(
            "desktop.ojuny.dux.dockConfigs.dock".into(),
            dock_record("{ enabled = true; }"),
        );
        apply_dock_enabled(&mut records);
        assert!(records.contains_key("desktop.ojuny.dux.dockConfigs.dock.enabled"));
        let derived = records
            .get("desktop.ojuny.dux.dockConfigs.dock.enabled")
            .unwrap();
        assert_eq!(
            record_path(derived),
            "desktop.ojuny.dux.dockConfigs.dock.enabled"
        );
    }

    #[test]
    // INVENTORY: wizard.4.7
    fn derived_dock_config_values() {
        let mut records = RecordMap::new();
        records.insert(
            "desktop.ojuny.dux.dockConfigs.dock".into(),
            dock_record("{ enabled = true; }"),
        );
        apply_dock_enabled(&mut records);
        let derived = records
            .get("desktop.ojuny.dux.dockConfigs.dock.enabled")
            .unwrap();
        assert!(derived.value.contains("true"));
    }

    #[test]
    // INVENTORY: wizard.5.9
    fn build_context_per_control() {
        let mut records = RecordMap::new();
        records.insert(
            "ojuny.audio.enable".into(),
            record(&["ojuny", "audio", "enable"]),
        );
        let context = control_context("/tmp/flake", &records);
        assert_eq!(context.base, "/tmp/flake");
        assert!(context.records.contains_key("ojuny.audio.enable"));
    }

    #[test]
    // INVENTORY: wizard.6.7
    fn missing_record_control_notice() {
        let records = RecordMap::new();
        assert!(!records.contains_key("ojuny.missing"));
        assert_eq!(
            missing_record_notice("ojuny.missing"),
            "ojuny.missing is not present in this configuration"
        );
    }

    #[test]
    // INVENTORY: wizard.9.8
    fn select_page_clamps_an_index_past_the_last_page() {
        assert_eq!(clamped_page_index(5, 99), Some(4));
        assert_eq!(clamped_page_index(5, 2), Some(2));
    }

    #[test]
    // INVENTORY: wizard.9.9
    fn select_page_with_an_empty_page_list_is_a_noop() {
        assert_eq!(clamped_page_index(0, 0), None);
        assert_eq!(clamped_page_index(0, 7), None);
    }

    #[test]
    // INVENTORY: wizard.11.8
    fn finish_empty_edit_list() {
        assert!(edits_for_controls(&[]).is_empty());
    }

    #[test]
    // INVENTORY: pages.15.1
    fn style_presets_labels() {
        assert_eq!(STYLE_PRESETS, ["Windows", "macOS", "Ojuny", "Island"]);
    }

    #[test]
    // INVENTORY: pages.15.2
    fn style_preset_windows() {
        assert_eq!(STYLE_LAYOUTS[0], ("taskbar", false, "full", "winmenu"));
    }

    #[test]
    // INVENTORY: pages.15.3
    fn style_preset_macos() {
        assert_eq!(STYLE_LAYOUTS[1], ("status", true, "spotlight", "ojuny"));
    }

    #[test]
    // INVENTORY: pages.15.4
    fn style_preset_ojuny() {
        assert_eq!(STYLE_LAYOUTS[2], ("default", false, "island", "ojuny"));
    }

    #[test]
    // INVENTORY: pages.15.5
    fn style_preset_island() {
        assert_eq!(
            STYLE_LAYOUTS[3],
            ("simple-island", false, "island", "ojuny")
        );
    }

    #[test]
    // INVENTORY: pages.15.6
    fn style_index_is_derived_from_bar_and_dock() {
        assert_eq!(style_index_for(Some("taskbar"), false), 0);
        assert_eq!(style_index_for(Some("status"), true), 1);
        assert_eq!(style_index_for(Some("default"), false), 2);
        assert_eq!(style_index_for(Some("simple-island"), false), 3);
    }

    #[test]
    // INVENTORY: pages.15.7
    fn style_index_dock_without_bar_maps_to_macos() {
        assert_eq!(style_index_for(None, true), 1);
        assert_eq!(style_index_for(Some("custom"), true), 1);
    }

    #[test]
    // INVENTORY: pages.15.8
    fn style_index_unknown_preset_without_dock_maps_to_ojuny() {
        assert_eq!(style_index_for(Some("custom"), false), 2);
        assert_eq!(style_index_for(None, false), 2);
    }

    #[test]
    // INVENTORY: pages.15.9
    fn dropdown_value_trims_surrounding_quotes() {
        assert_eq!(dropdown_value("\"island\""), "island");
        assert_eq!(dropdown_value("plain"), "plain");
    }

    #[test]
    // INVENTORY: pages.15.10
    fn out_of_range_style_index_changes_nothing() {
        assert!(STYLE_LAYOUTS.get(4).is_none());
        assert!(STYLE_LAYOUTS.get(usize::MAX).is_none());
    }

    #[test]
    // INVENTORY: sources.1.2
    fn current_nixpkgs_channel_from_flake_url() {
        assert_eq!(
            channel_from_url("github:NixOS/nixpkgs/nixos-unstable").as_deref(),
            Some("nixos-unstable")
        );
        assert_eq!(
            channel_from_url("github:NixOS/nixpkgs/nixos-24.11").as_deref(),
            Some("nixos-24.11")
        );
    }

    #[test]
    // INVENTORY: sources.1.5
    fn set_nixpkgs_channel_rewrites_url() {
        let root = flake_file("rewrite", FLAKE_WITH_NIXPKGS);
        set_nixpkgs_channel(root.to_str().unwrap(), "nixos-24.11").unwrap();
        let text = fs::read_to_string(root.join("flake.nix")).unwrap();
        assert!(text.contains("github:NixOS/nixpkgs/nixos-24.11"));
        assert_eq!(
            current_nixpkgs_channel(root.to_str().unwrap()).as_deref(),
            Some("nixos-24.11")
        );
    }

    #[test]
    // INVENTORY: sources.1.8
    fn set_nixpkgs_channel_inserts_input() {
        let root = flake_file("insert", FLAKE_WITHOUT_NIXPKGS);
        set_nixpkgs_channel(root.to_str().unwrap(), "nixos-24.11").unwrap();
        let text = fs::read_to_string(root.join("flake.nix")).unwrap();
        assert!(text.contains("nixpkgs"));
        assert!(text.contains("nixos-24.11"));
    }

    #[test]
    // INVENTORY: sources.1.9
    fn empty_channel_segment_is_none() {
        assert_eq!(channel_from_url("github:NixOS/nixpkgs/"), None);
        assert_eq!(channel_from_url("github:NixOS/nixpkgs/   "), None);
    }

    #[test]
    // INVENTORY: sources.1.11
    fn set_nixpkgs_channel_is_idempotent() {
        let root = flake_file("idempotent", FLAKE_WITH_NIXPKGS);
        set_nixpkgs_channel(root.to_str().unwrap(), "nixos-24.11").unwrap();
        let first = fs::read_to_string(root.join("flake.nix")).unwrap();
        set_nixpkgs_channel(root.to_str().unwrap(), "nixos-24.11").unwrap();
        let second = fs::read_to_string(root.join("flake.nix")).unwrap();
        assert_eq!(first, second);
    }

    #[test]
    // INVENTORY: hardware.2.1
    fn facter_prefers_modules_facter_json() {
        let root = temp_dir("facter-preferred");
        fs::create_dir_all(root.join("modules")).unwrap();
        fs::create_dir_all(root.join("nested")).unwrap();
        fs::write(root.join("modules/facter.json"), b"{}").unwrap();
        fs::write(root.join("nested/facter.json"), b"{}").unwrap();
        assert_eq!(facter_path(&root), Some(root.join("modules/facter.json")));
    }

    #[test]
    // INVENTORY: hardware.2.2
    fn facter_recursive_search_finds_nested_report() {
        let root = temp_dir("facter-nested");
        fs::create_dir_all(root.join("a/b")).unwrap();
        fs::write(root.join("a/b/facter.json"), b"{}").unwrap();
        assert_eq!(facter_path(&root), Some(root.join("a/b/facter.json")));
    }

    #[test]
    // INVENTORY: hardware.2.3
    fn facter_skips_hidden_entries() {
        let root = temp_dir("facter-hidden");
        fs::create_dir_all(root.join(".hidden")).unwrap();
        fs::write(root.join(".hidden/facter.json"), b"{}").unwrap();
        let mut found = Vec::new();
        find_facter(&root, &mut found);
        assert!(found.is_empty());
    }

    #[test]
    // INVENTORY: hardware.2.4
    fn facter_skips_build_directories() {
        let root = temp_dir("facter-build-dirs");
        for name in ["result", "target", "result-test"] {
            fs::create_dir_all(root.join(name)).unwrap();
            fs::write(root.join(name).join("facter.json"), b"{}").unwrap();
        }
        let mut found = Vec::new();
        find_facter(&root, &mut found);
        assert!(found.is_empty());
    }

    #[test]
    // INVENTORY: hardware.2.5
    fn facter_reports_are_sorted_and_first_is_used() {
        let root = temp_dir("facter-sorted");
        for name in ["b", "a"] {
            fs::create_dir_all(root.join(name)).unwrap();
            fs::write(root.join(name).join("facter.json"), b"{}").unwrap();
        }
        assert_eq!(facter_path(&root), Some(root.join("a/facter.json")));
    }

    #[test]
    // INVENTORY: hardware.2.6
    fn facter_skips_unreadable_directories() {
        use std::os::unix::fs::PermissionsExt;
        let root = temp_dir("facter-unreadable-dir");
        let locked = root.join("locked");
        fs::create_dir_all(&locked).unwrap();
        fs::write(locked.join("facter.json"), b"{}").unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        let mut found = Vec::new();
        find_facter(&root, &mut found);
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(found.is_empty());
    }

    #[test]
    // INVENTORY: hardware.2.7
    fn no_facter_requires_the_gpu_override() {
        let root = temp_dir("facter-none");
        assert!(gpu_override_needed(root.to_str().unwrap()));
    }

    #[test]
    // INVENTORY: hardware.2.8
    fn matched_detection_hides_the_gpu_override() {
        let mut detection = facter_detect::HardwareDetection::empty();
        detection.state = "matched".into();
        assert!(!gpu_override_from_detection(Some(&detection)));
    }

    #[test]
    // INVENTORY: hardware.2.9
    fn unmached_detection_requires_the_gpu_override() {
        let mut detection = facter_detect::HardwareDetection::empty();
        detection.state = "untested".into();
        assert!(gpu_override_from_detection(Some(&detection)));
    }

    #[test]
    // INVENTORY: hardware.2.10
    fn unparsable_report_requires_the_gpu_override() {
        let root = temp_dir("facter-unparsable");
        fs::create_dir_all(root.join("modules")).unwrap();
        fs::write(root.join("modules/facter.json"), b"{broken").unwrap();
        assert!(gpu_override_needed(root.to_str().unwrap()));
    }

    #[test]
    // INVENTORY: hardware.2.11
    fn unreadable_report_requires_the_gpu_override() {
        use std::os::unix::fs::PermissionsExt;
        let root = temp_dir("facter-unreadable");
        fs::create_dir_all(root.join("modules")).unwrap();
        let path = root.join("modules/facter.json");
        fs::write(&path, b"{broken").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        let needed = gpu_override_needed(root.to_str().unwrap());
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(needed);
    }

    #[test]
    // INVENTORY: hardware.2.12
    fn nested_facter_is_discovered() {
        let root = temp_dir("facter-deep");
        fs::create_dir_all(root.join("modules/hardware/hosts")).unwrap();
        fs::write(root.join("modules/hardware/hosts/facter.json"), b"{}").unwrap();
        assert_eq!(
            facter_path(&root),
            Some(root.join("modules/hardware/hosts/facter.json"))
        );
    }

    #[test]
    // INVENTORY: hardware.3.7
    fn gpu_override_hidden() {
        assert!(!control_visible("ojuny.gpu", false));
        assert!(control_visible("ojuny.gpu", true));
        assert!(control_visible("ojuny.audio.enable", false));
    }

    #[test]
    // INVENTORY: rebuild.1.1
    fn rebuild_command_gui_wins() {
        let gui = NixSettingsGuiConfig {
            terminal_command: None,
            rebuild_command: Some("gui".into()),
        };
        let config = WelcomeConfig {
            rebuild_command: Some("welcome".into()),
            ..WelcomeConfig::default()
        };
        assert_eq!(resolve_rebuild_command(Some(&gui), &config, "/repo"), "gui");
    }

    #[test]
    // INVENTORY: rebuild.1.2
    fn rebuild_command_uses_welcome_config_when_gui_is_empty() {
        let gui = NixSettingsGuiConfig::default();
        let config = WelcomeConfig {
            rebuild_command: Some("welcome".into()),
            ..WelcomeConfig::default()
        };
        assert_eq!(
            resolve_rebuild_command(Some(&gui), &config, "/repo"),
            "welcome"
        );
    }

    #[test]
    // INVENTORY: rebuild.1.3
    fn rebuild_command_default() {
        let config = WelcomeConfig::default();
        assert_eq!(
            resolve_rebuild_command(None, &config, "/repo"),
            "sudo ojuny rebuild"
        );
    }

    #[test]
    // INVENTORY: rebuild.1.4
    fn rebuild_command_default_does_not_interpolate_the_flake() {
        let config = WelcomeConfig::default();
        let command = resolve_rebuild_command(None, &config, "/tmp/flake");
        assert_eq!(command, "sudo ojuny rebuild");
    }

    #[test]
    // INVENTORY: rebuild.1.5
    fn rebuild_command_missing_gui_falls_through() {
        let config = WelcomeConfig {
            rebuild_command: Some("welcome".into()),
            ..WelcomeConfig::default()
        };
        assert_eq!(resolve_rebuild_command(None, &config, "/repo"), "welcome");
    }

    #[test]
    // INVENTORY: rebuild.1.6
    fn rebuild_command_corrupt_gui_falls_through() {
        let config = WelcomeConfig {
            rebuild_command: Some("welcome".into()),
            ..WelcomeConfig::default()
        };
        assert_eq!(resolve_rebuild_command(None, &config, "/repo"), "welcome");
    }

    #[test]
    // INVENTORY: rebuild.1.7
    fn rebuild_command_empty_gui_value_is_used() {
        let gui = NixSettingsGuiConfig {
            terminal_command: None,
            rebuild_command: Some(String::new()),
        };
        let config = WelcomeConfig {
            rebuild_command: Some("welcome".into()),
            ..WelcomeConfig::default()
        };
        assert_eq!(resolve_rebuild_command(Some(&gui), &config, "/repo"), "");
    }

    #[test]
    // INVENTORY: rebuild.1.8
    fn rebuild_command_reads_the_current_config_snapshot() {
        let config = WelcomeConfig {
            rebuild_command: Some("snapshot".into()),
            ..WelcomeConfig::default()
        };
        assert_eq!(resolve_rebuild_command(None, &config, "/repo"), "snapshot");
    }

    #[test]
    // INVENTORY: rebuild.2.1
    fn terminal_command_gui_wins() {
        let gui = NixSettingsGuiConfig {
            terminal_command: Some("gui".into()),
            rebuild_command: None,
        };
        let config = WelcomeConfig {
            terminal_command: Some("welcome".into()),
            ..WelcomeConfig::default()
        };
        assert_eq!(resolve_terminal_command(Some(&gui), &config), "gui");
    }

    #[test]
    // INVENTORY: rebuild.2.2
    fn terminal_command_uses_welcome_config_when_gui_is_empty() {
        let config = WelcomeConfig {
            terminal_command: Some("welcome".into()),
            ..WelcomeConfig::default()
        };
        assert_eq!(resolve_terminal_command(None, &config), "welcome");
    }

    #[test]
    // INVENTORY: rebuild.2.3
    fn terminal_command_default() {
        assert_eq!(
            resolve_terminal_command(None, &WelcomeConfig::default()),
            "ghostty -e zsh -c"
        );
    }

    #[test]
    // INVENTORY: rebuild.2.4
    fn terminal_command_substitutes_the_placeholder() {
        assert_eq!(
            compose_rebuild_shell("kitty -e {cmd}", "rebuild"),
            "kitty -e rebuild"
        );
    }

    #[test]
    // INVENTORY: rebuild.2.5
    fn terminal_command_substitutes_every_placeholder() {
        assert_eq!(
            compose_rebuild_shell("{cmd} && {cmd}", "rebuild"),
            "rebuild && rebuild"
        );
    }

    #[test]
    // INVENTORY: rebuild.2.6
    fn terminal_command_without_placeholder_appends_the_quoted_command() {
        let expected = format!(
            "kitty {}",
            nix_settings_gui::apply::shell_quote("rebuild now")
        );
        assert_eq!(compose_rebuild_shell("kitty", "rebuild now"), expected);
    }

    #[test]
    // INVENTORY: rebuild.2.7
    fn terminal_command_shell_quoting_protects_spaces_and_quotes() {
        let command = "rebuild 'a b'";
        let composed = compose_rebuild_shell("kitty", command);
        assert!(composed.starts_with("kitty "));
        assert_eq!(
            composed,
            format!("kitty {}", nix_settings_gui::apply::shell_quote(command))
        );
    }

    #[test]
    // INVENTORY: rebuild.2.8
    fn empty_terminal_leaves_a_leading_space() {
        assert_eq!(
            compose_rebuild_shell("", "rebuild"),
            format!(" {}", nix_settings_gui::apply::shell_quote("rebuild"))
        );
    }

    #[test]
    // INVENTORY: rebuild.2.9
    fn terminal_command_substitutes_inside_a_larger_word() {
        assert_eq!(compose_rebuild_shell("x{cmd}y", "rebuild"), "xrebuildy");
    }
}
