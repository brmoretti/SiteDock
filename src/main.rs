mod browser;
mod manager;
mod models;

use browser::BrowserType;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, CheckButton, DropDown, Entry,
    FileDialog, Image, Label, ListBox, ListBoxRow, Orientation, ScrolledWindow, SelectionMode,
    StringList,
};
use manager::WebAppManager;
use models::{WebApp, WebAppDraft};
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let app = Application::builder()
        .application_id("org.x.webapp-manager-rs")
        .build();
    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    let manager = Rc::new(WebAppManager::new().expect("failed to initialize manager"));
    let selected: Rc<RefCell<Option<WebApp>>> = Rc::new(RefCell::new(None));
    let is_new_entry = Rc::new(RefCell::new(false));

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Web Apps (Rust)")
        .default_width(1100)
        .default_height(700)
        .build();

    let root = GtkBox::new(Orientation::Horizontal, 12);
    root.set_margin_top(12);
    root.set_margin_bottom(12);
    root.set_margin_start(12);
    root.set_margin_end(12);

    let list = ListBox::new();
    list.set_selection_mode(SelectionMode::Single);
    let list_scroll = ScrolledWindow::builder().child(&list).min_content_width(240).build();
    list_scroll.set_vexpand(true);
    list_scroll.set_hexpand(true);
    list_scroll.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Automatic);
    let left_panel = GtkBox::new(Orientation::Vertical, 8);
    left_panel.set_vexpand(true);
    left_panel.set_hexpand(false);
    left_panel.set_width_request(260);
    let add_btn = Button::with_label("New");
    left_panel.append(&add_btn);
    left_panel.append(&list_scroll);

    let form = GtkBox::new(Orientation::Vertical, 8);
    form.set_hexpand(true);
    let name = Entry::builder().placeholder_text("Name").build();
    let desc = Entry::builder().placeholder_text("Description").build();
    let url = Entry::builder().placeholder_text("URL").build();
    let fetch_favicon = CheckButton::with_label("Fetch favicon");
    fetch_favicon.set_active(true);
    let icon = Entry::builder().placeholder_text("Icon name or absolute path").build();
    let icon_preview = Image::from_icon_name("web-browser");
    icon_preview.set_pixel_size(48);

    let browsers = Rc::new(manager.detected_browsers());
    let browser_names: Rc<Vec<String>> = Rc::new(browsers.iter().map(|b| b.name.to_string()).collect());
    let browser_model = StringList::new(
        &browser_names
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
    );
    let browser_combo = DropDown::new(Some(browser_model.clone()), None::<gtk4::Expression>);
    browser_combo.set_selected(0);

    let custom = Entry::builder().placeholder_text("Custom parameters").build();
    let isolated = CheckButton::with_label("Isolated profile");
    isolated.set_active(true);
    let isolated_help = Button::with_label("?");
    isolated_help.set_tooltip_text(Some(
        "When enabled, the web app uses a dedicated browser profile so cookies, sessions, and settings stay separate from your main browser.",
    ));
    isolated_help.set_valign(gtk4::Align::Center);
    let isolated_row = GtkBox::new(Orientation::Horizontal, 6);
    isolated_row.append(&isolated);
    isolated_row.append(&isolated_help);
    let navbar = CheckButton::with_label("Show navbar (Firefox family)");
    let privatewindow = CheckButton::with_label("Private window");

    let actions = GtkBox::new(Orientation::Horizontal, 8);
    let save_btn = Button::with_label("Save");
    let delete_btn = Button::with_label("Delete");
    let run_btn = Button::with_label("Run");
    let choose_icon_btn = Button::with_label("Choose icon");
    choose_icon_btn.set_sensitive(false);
    actions.append(&save_btn);
    actions.append(&delete_btn);
    actions.append(&run_btn);

    form.append(&Label::new(Some("Name")));
    form.append(&name);
    form.append(&Label::new(Some("Description")));
    form.append(&desc);
    form.append(&Label::new(Some("URL")));
    form.append(&url);
    form.append(&fetch_favicon);
    form.append(&Label::new(Some("Icon")));
    form.append(&icon);
    form.append(&icon_preview);
    form.append(&choose_icon_btn);
    form.append(&Label::new(Some("Browser")));
    form.append(&browser_combo);
    form.append(&Label::new(Some("Custom parameters")));
    form.append(&custom);
    form.append(&isolated_row);
    form.append(&navbar);
    form.append(&privatewindow);
    form.append(&actions);

    root.append(&left_panel);
    root.append(&form);
    window.set_child(Some(&root));
    form.set_visible(false);
    save_btn.set_sensitive(false);
    run_btn.set_sensitive(false);

    let refresh_list = {
        let list = list.clone();
        let manager = Rc::clone(&manager);
        move || {
            while let Some(child) = list.first_child() {
                list.remove(&child);
            }
            if let Ok(apps) = manager.webapps() {
                for app in apps {
                    let row = ListBoxRow::new();
                    row.set_selectable(true);
                    let txt = format!("{}  [{}]", app.name, app.web_browser);
                    row.set_child(Some(&Label::new(Some(&txt))));
                    row.set_widget_name(&app.path.to_string_lossy());
                    list.append(&row);
                }
            }
        }
    };

    refresh_list();

    {
        let manager = Rc::clone(&manager);
        let selected = Rc::clone(&selected);
        let name = name.clone();
        let desc = desc.clone();
        let url = url.clone();
        let icon = icon.clone();
        let custom = custom.clone();
        let isolated = isolated.clone();
        let navbar = navbar.clone();
        let privatewindow = privatewindow.clone();
        let browser_combo = browser_combo.clone();
        let browser_names = Rc::clone(&browser_names);
        let save_btn = save_btn.clone();
        let delete_btn = delete_btn.clone();
        let run_btn = run_btn.clone();
        let icon_preview = icon_preview.clone();
        let form = form.clone();
        let is_new_entry = Rc::clone(&is_new_entry);

        list.connect_row_selected(move |_l, row| {
            let Some(row) = row else {
                form.set_visible(false);
                return;
            };
            form.set_visible(true);
            let path = row.widget_name().to_string();
            if path == "__new__" {
                name.set_text("");
                desc.set_text("");
                url.set_text("");
                icon.set_text("web-browser");
                custom.set_text("");
                isolated.set_active(true);
                navbar.set_active(false);
                privatewindow.set_active(false);
                *selected.borrow_mut() = None;
                *is_new_entry.borrow_mut() = true;
                delete_btn.set_label("Cancel");
                run_btn.set_sensitive(false);
                save_btn.set_sensitive(required_fields_ok(&name, &url));
                set_icon_preview(&icon_preview, "web-browser");
                return;
            }
            let apps = manager.webapps().unwrap_or_default();
            if let Some(app) = apps.into_iter().find(|a| a.path.to_string_lossy().to_string() == path) {
                name.set_text(&app.name);
                desc.set_text(&app.desc);
                url.set_text(&app.url);
                icon.set_text(&app.icon);
                custom.set_text(&app.custom_parameters);
                isolated.set_active(app.isolate_profile);
                navbar.set_active(app.navbar);
                privatewindow.set_active(app.privatewindow);
                set_dropdown_to_text(&browser_combo, &browser_names, &app.web_browser);
                set_icon_preview(&icon_preview, &app.icon);
                *selected.borrow_mut() = Some(app);
                *is_new_entry.borrow_mut() = false;
                delete_btn.set_label("Delete");
                run_btn.set_sensitive(true);
                save_btn.set_sensitive(true);
            }
        });
    }

    {
        let selected = Rc::clone(&selected);
        let name = name.clone();
        let desc = desc.clone();
        let url = url.clone();
        let icon = icon.clone();
        let custom = custom.clone();
        let isolated = isolated.clone();
        let navbar = navbar.clone();
        let privatewindow = privatewindow.clone();
        let list = list.clone();
        let icon_preview = icon_preview.clone();
        let form = form.clone();
        let is_new_entry = Rc::clone(&is_new_entry);
        let delete_btn = delete_btn.clone();
        let run_btn = run_btn.clone();
        let save_btn = save_btn.clone();
        add_btn.connect_clicked(move |_| {
            if let Some(row) = find_row_by_name(&list, "__new__") {
                list.select_row(Some(&row));
            } else {
                let row = ListBoxRow::new();
                row.set_selectable(true);
                row.set_widget_name("__new__");
                row.set_child(Some(&Label::new(Some("New Web App  [unsaved]"))));
                list.append(&row);
                list.select_row(Some(&row));
            }
            form.set_visible(true);
            name.set_text("");
            desc.set_text("");
            url.set_text("");
            icon.set_text("web-browser");
            custom.set_text("");
            isolated.set_active(true);
            navbar.set_active(false);
            privatewindow.set_active(false);
            *selected.borrow_mut() = None;
            *is_new_entry.borrow_mut() = true;
            delete_btn.set_label("Cancel");
            run_btn.set_sensitive(false);
            save_btn.set_sensitive(false);
            set_icon_preview(&icon_preview, "web-browser");
        });
    }

    {
        let manager = Rc::clone(&manager);
        let selected = Rc::clone(&selected);
        let browsers = Rc::clone(&browsers);
        let name = name.clone();
        let desc = desc.clone();
        let url = url.clone();
        let icon = icon.clone();
        let custom = custom.clone();
        let isolated = isolated.clone();
        let navbar = navbar.clone();
        let privatewindow = privatewindow.clone();
        let browser_combo = browser_combo.clone();
        let browser_names = Rc::clone(&browser_names);
        let fetch_favicon = fetch_favicon.clone();
        let icon_preview = icon_preview.clone();
        let refresh = refresh_list.clone();
        let delete_btn = delete_btn.clone();
        let run_btn = run_btn.clone();
        let is_new_entry = Rc::clone(&is_new_entry);

        save_btn.connect_clicked(move |_| {
            let mut icon_value = icon.text().to_string();
            if fetch_favicon.is_active() {
                if let Ok(mut icons) = manager.download_favicons(&url.text()) {
                    icons.sort();
                    if let Some(first) = icons.first() {
                        icon_value = first.to_string_lossy().to_string();
                        icon.set_text(&icon_value);
                        set_icon_preview(&icon_preview, &icon_value);
                    }
                }
            }
            let draft = WebAppDraft {
                name: name.text().to_string(),
                desc: desc.text().to_string(),
                url: url.text().to_string(),
                icon: icon_value,
                category: "WebApps".to_string(),
                custom_parameters: custom.text().to_string(),
                isolate_profile: isolated.is_active(),
                navbar: navbar.is_active(),
                privatewindow: privatewindow.is_active(),
            };
            if draft.name.trim().is_empty() || draft.url.trim().is_empty() {
                return;
            }

            let selected_browser_name = selected_dropdown_text(&browser_combo, &browser_names)
                .unwrap_or_default();
            let browser = browsers
                .iter()
                .find(|b| b.name == selected_browser_name)
                .or_else(|| browsers.first())
                .expect("no browsers configured");

            if let Some(existing) = selected.borrow().as_ref() {
                let _ = manager.edit_webapp(existing, &draft, browser);
            } else {
                let _ = manager.create_webapp(&draft, browser);
            }
            *is_new_entry.borrow_mut() = false;
            delete_btn.set_label("Delete");
            run_btn.set_sensitive(true);
            refresh();
        });
    }

    {
        let manager = Rc::clone(&manager);
        let selected = Rc::clone(&selected);
        let refresh = refresh_list.clone();
        let list = list.clone();
        let name = name.clone();
        let desc = desc.clone();
        let url = url.clone();
        let icon = icon.clone();
        let custom = custom.clone();
        let isolated = isolated.clone();
        let navbar = navbar.clone();
        let privatewindow = privatewindow.clone();
        let icon_preview = icon_preview.clone();
        let save_btn = save_btn.clone();
        let run_btn = run_btn.clone();
        let delete_btn = delete_btn.clone();
        let form = form.clone();
        let is_new_entry = Rc::clone(&is_new_entry);
        let delete_btn_for_signal = delete_btn.clone();
        delete_btn_for_signal.connect_clicked(move |_| {
            if *is_new_entry.borrow() {
                if let Some(row) = find_row_by_name(&list, "__new__") {
                    list.remove(&row);
                }
                name.set_text("");
                desc.set_text("");
                url.set_text("");
                icon.set_text("web-browser");
                set_icon_preview(&icon_preview, "web-browser");
                custom.set_text("");
                isolated.set_active(true);
                navbar.set_active(false);
                privatewindow.set_active(false);
                *selected.borrow_mut() = None;
                *is_new_entry.borrow_mut() = false;
                save_btn.set_sensitive(false);
                run_btn.set_sensitive(false);
                delete_btn.set_label("Delete");
                list.unselect_all();
                form.set_visible(false);
                return;
            }
            let app_to_delete = selected.borrow().clone();
            if let Some(app) = app_to_delete.as_ref() {
                let _ = manager.delete_webapp(app);
                *selected.borrow_mut() = None;
                *is_new_entry.borrow_mut() = false;
                delete_btn.set_label("Delete");
                save_btn.set_sensitive(false);
                run_btn.set_sensitive(false);
                refresh();
                list.unselect_all();
                form.set_visible(false);
            }
        });
    }

    {
        let manager = Rc::clone(&manager);
        let selected = Rc::clone(&selected);
        run_btn.connect_clicked(move |_| {
            if let Some(app) = selected.borrow().as_ref() {
                let _ = manager.run_webapp(app);
            }
        });
    }

    {
        let window = window.clone();
        let icon = icon.clone();
        let icon_preview = icon_preview.clone();
        choose_icon_btn.connect_clicked(move |_| {
            let chooser = FileDialog::builder().title("Choose Icon").build();
            let icon = icon.clone();
            let icon_preview = icon_preview.clone();
            chooser.open(
                Some(&window),
                None::<&gtk4::gio::Cancellable>,
                move |result| {
                    if let Ok(file) = result {
                        if let Some(path) = file.path() {
                            icon.set_text(&path.to_string_lossy());
                            set_icon_preview(&icon_preview, &path.to_string_lossy());
                        }
                    }
                },
            );
        });
    }

    {
        let save_btn = save_btn.clone();
        let name = name.clone();
        let url = url.clone();
        let is_new_entry = Rc::clone(&is_new_entry);
        let name_for_signal = name.clone();
        name_for_signal.connect_changed(move |_| {
            if *is_new_entry.borrow() {
                save_btn.set_sensitive(required_fields_ok(&name, &url));
            }
        });
    }

    {
        let save_btn = save_btn.clone();
        let name = name.clone();
        let url = url.clone();
        let is_new_entry = Rc::clone(&is_new_entry);
        let url_for_signal = url.clone();
        url_for_signal.connect_changed(move |_| {
            if *is_new_entry.borrow() {
                save_btn.set_sensitive(required_fields_ok(&name, &url));
            }
        });
    }

    {
        let url = url.clone();
        let icon = icon.clone();
        let fetch_favicon = fetch_favicon.clone();
        let manager = Rc::clone(&manager);
        let icon_preview = icon_preview.clone();
        url.connect_has_focus_notify(move |entry| {
            if entry.has_focus() || !fetch_favicon.is_active() {
                return;
            }
            if entry.text().trim().is_empty() {
                return;
            }
            if let Ok(mut icons) = manager.download_favicons(&entry.text()) {
                icons.sort();
                if let Some(first) = icons.first() {
                    let value = first.to_string_lossy().to_string();
                    icon.set_text(&value);
                    set_icon_preview(&icon_preview, &value);
                }
            }
        });
    }

    {
        let choose_icon_btn = choose_icon_btn.clone();
        let icon = icon.clone();
        let icon_preview = icon_preview.clone();
        fetch_favicon.connect_toggled(move |toggle| {
            let manual = !toggle.is_active();
            choose_icon_btn.set_sensitive(manual);
            icon.set_sensitive(manual);
            icon.set_editable(manual);
            set_icon_preview(&icon_preview, &icon.text());
        });
    }

    {
        let icon_preview = icon_preview.clone();
        icon.connect_changed(move |entry| {
            set_icon_preview(&icon_preview, &entry.text());
        });
    }

    {
        let isolated = isolated.clone();
        let navbar = navbar.clone();
        let browsers = Rc::clone(&browsers);
        let browser_names = Rc::clone(&browser_names);
        browser_combo.connect_selected_notify(move |c| {
            let name = selected_dropdown_text(c, &browser_names).unwrap_or_default();
            let firefox_like = browsers
                .iter()
                .find(|b| b.name == name)
                .map(|b| {
                    matches!(
                        b.browser_type,
                        BrowserType::Firefox
                            | BrowserType::FirefoxFlatpak
                            | BrowserType::FirefoxSnap
                            | BrowserType::ZenFlatpak
                            | BrowserType::LibreWolfFlatpak
                            | BrowserType::FloorpFlatpak
                    )
                })
                .unwrap_or(false);
            isolated.set_visible(!firefox_like);
            navbar.set_visible(firefox_like);
        });
    }

    icon.set_sensitive(false);
    icon.set_editable(false);
    window.present();
}

fn selected_dropdown_text(dropdown: &DropDown, items: &[String]) -> Option<String> {
    let idx = dropdown.selected();
    if idx == gtk4::INVALID_LIST_POSITION {
        return None;
    }
    items.get(idx as usize).cloned()
}

fn set_dropdown_to_text(dropdown: &DropDown, items: &[String], target: &str) {
    if let Some((idx, _)) = items.iter().enumerate().find(|(_, value)| value.as_str() == target) {
        dropdown.set_selected(idx as u32);
    }
}

fn find_row_by_name(list: &ListBox, row_name: &str) -> Option<ListBoxRow> {
    let mut child = list.first_child();
    while let Some(current) = child {
        if let Ok(row) = current.clone().downcast::<ListBoxRow>() {
            if row.widget_name() == row_name {
                return Some(row);
            }
        }
        child = current.next_sibling();
    }
    None
}

fn required_fields_ok(name: &Entry, url: &Entry) -> bool {
    !name.text().trim().is_empty() && !url.text().trim().is_empty()
}

fn set_icon_preview(preview: &Image, icon_value: &str) {
    let trimmed = icon_value.trim();
    if trimmed.is_empty() {
        preview.set_icon_name(Some("web-browser"));
        return;
    }
    let path = std::path::Path::new(trimmed);
    if path.is_file() {
        preview.set_from_file(Some(path));
    } else {
        preview.set_icon_name(Some(trimmed));
    }
}
