use anyhow::{anyhow, Context, Result};
use image::DynamicImage;
use rand::{distributions::Uniform, Rng};
use regex::Regex;
use reqwest::blocking::Client;
use scraper::{Html, Selector};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use url::Url;

use crate::browser::{supported_browsers, Browser, BrowserType};
use crate::models::{WebApp, WebAppDraft};

#[derive(Clone)]
pub struct Paths {
    pub ice_dir: PathBuf,
    pub apps_dir: PathBuf,
    pub profiles_dir: PathBuf,
    pub firefox_profiles_dir: PathBuf,
    pub firefox_flatpak_profiles_dir: PathBuf,
    pub firefox_snap_profiles_dir: PathBuf,
    pub librewolf_flatpak_profiles_dir: PathBuf,
    pub floorp_flatpak_profiles_dir: PathBuf,
    pub epiphany_profiles_dir: PathBuf,
    pub falkon_profiles_dir: PathBuf,
    pub zen_flatpak_profiles_dir: PathBuf,
    pub icons_dir: PathBuf,
}

impl Paths {
    pub fn new() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let ice_dir = PathBuf::from(format!("{home}/.local/share/ice"));
        Self {
            apps_dir: PathBuf::from(format!("{home}/.local/share/applications")),
            profiles_dir: ice_dir.join("profiles"),
            firefox_profiles_dir: ice_dir.join("firefox"),
            firefox_flatpak_profiles_dir: PathBuf::from(format!("{home}/.var/app/org.mozilla.firefox/data/ice/firefox")),
            firefox_snap_profiles_dir: PathBuf::from(format!("{home}/snap/firefox/common/.mozilla/firefox")),
            librewolf_flatpak_profiles_dir: PathBuf::from(format!("{home}/.var/app/io.gitlab.librewolf-community/data/ice/librewolf")),
            floorp_flatpak_profiles_dir: PathBuf::from(format!("{home}/.var/app/one.ablaze.floorp/data")),
            epiphany_profiles_dir: ice_dir.join("epiphany"),
            falkon_profiles_dir: ice_dir.join("falkon"),
            zen_flatpak_profiles_dir: PathBuf::from(format!("{home}/.var/app/app.zen_browser.zen/data/ice/zen")),
            icons_dir: ice_dir.join("icons"),
            ice_dir,
        }
    }
}

pub struct WebAppManager {
    pub paths: Paths,
}

impl WebAppManager {
    pub fn new() -> Result<Self> {
        let paths = Paths::new();
        for dir in [
            &paths.ice_dir,
            &paths.apps_dir,
            &paths.profiles_dir,
            &paths.firefox_profiles_dir,
            &paths.firefox_flatpak_profiles_dir,
            &paths.icons_dir,
            &paths.epiphany_profiles_dir,
            &paths.falkon_profiles_dir,
        ] {
            fs::create_dir_all(dir)?;
        }
        Ok(Self { paths })
    }

    pub fn detected_browsers(&self) -> Vec<Browser> {
        supported_browsers()
            .into_iter()
            .filter(|b| Path::new(b.test_path).exists() || !b.test_path.starts_with('/'))
            .collect()
    }

    pub fn webapps(&self) -> Result<Vec<WebApp>> {
        let mut result = vec![];
        for entry in fs::read_dir(&self.paths.apps_dir)? {
            let path = entry?.path();
            let Some(name) = path.file_name().and_then(|s| s.to_str()) else { continue };
            if !name.to_ascii_lowercase().starts_with("webapp-") || !name.ends_with(".desktop") {
                continue;
            }
            if let Ok(app) = self.parse_webapp(&path) {
                result.push(app);
            }
        }
        result.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(result)
    }

    fn parse_webapp(&self, path: &Path) -> Result<WebApp> {
        let content = fs::read_to_string(path)?;
        let startup = content.lines().find(|l| l.starts_with("StartupWMClass="));
        if startup.is_none() {
            return Err(anyhow!("not a webapp desktop file"));
        }
        let mut kv: HashMap<String, String> = HashMap::new();
        for line in content.lines() {
            if let Some((k, v)) = line.split_once('=') {
                kv.insert(k.to_string(), v.to_string());
            }
        }
        let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or_default();
        let codename = filename
            .replace("webapp-", "")
            .replace("WebApp-", "")
            .replace(".desktop", "");

        Ok(WebApp {
            path: path.to_path_buf(),
            codename,
            name: kv.get("Name").cloned().unwrap_or_default(),
            desc: kv.get("Comment").cloned().unwrap_or_default(),
            icon: kv.get("Icon").cloned().unwrap_or_else(|| "web-browser".into()),
            exec: kv.get("Exec").cloned().unwrap_or_default(),
            web_browser: kv.get("X-WebApp-Browser").cloned().unwrap_or_default(),
            url: kv.get("X-WebApp-URL").cloned().unwrap_or_default(),
            custom_parameters: kv.get("X-WebApp-CustomParameters").cloned().unwrap_or_default(),
            isolate_profile: kv.get("X-WebApp-Isolated").map(|s| s == "true").unwrap_or(true),
            navbar: kv.get("X-WebApp-Navbar").map(|s| s == "true").unwrap_or(false),
            privatewindow: kv.get("X-WebApp-PrivateWindow").map(|s| s == "true").unwrap_or(false),
        })
    }

    pub fn create_webapp(&self, draft: &WebAppDraft, browser: &Browser) -> Result<()> {
        let codename = format!("{}{}", alpha_only(&draft.name), random_4_digits());
        let path = self.paths.apps_dir.join(format!("WebApp-{codename}.desktop"));
        self.write_webapp(&path, &codename, draft, browser)
    }

    pub fn edit_webapp(&self, existing: &WebApp, draft: &WebAppDraft, browser: &Browser) -> Result<()> {
        self.write_webapp(&existing.path, &existing.codename, draft, browser)
    }

    fn write_webapp(&self, path: &Path, codename: &str, draft: &WebAppDraft, browser: &Browser) -> Result<()> {
        let desc = draft.desc.trim();
        let exec_string = self.get_exec_string(browser, codename, draft)?;
        let mut file = fs::File::create(path)?;
        writeln!(file, "[Desktop Entry]")?;
        writeln!(file, "Version=1.0")?;
        writeln!(file, "Name={}", draft.name)?;
        writeln!(file, "Comment={desc}")?;
        writeln!(file, "Exec={exec_string}")?;
        writeln!(file, "Terminal=false")?;
        writeln!(file, "X-MultipleArgs=false")?;
        writeln!(file, "Type=Application")?;
        writeln!(file, "Icon={}", draft.icon)?;
        writeln!(file, "Categories=GTK;{};", draft.category)?;
        writeln!(file, "MimeType=text/html;text/xml;application/xhtml_xml;")?;
        writeln!(file, "StartupWMClass=WebApp-{codename}")?;
        writeln!(file, "StartupNotify=true")?;
        writeln!(file, "X-WebApp-Browser={}", browser.name)?;
        writeln!(file, "X-WebApp-URL={}", normalize_url(&draft.url)?)?;
        writeln!(file, "X-WebApp-CustomParameters={}", draft.custom_parameters)?;
        writeln!(file, "X-WebApp-Navbar={}", bool_string(draft.navbar))?;
        writeln!(file, "X-WebApp-PrivateWindow={}", bool_string(draft.privatewindow))?;
        writeln!(file, "X-WebApp-Isolated={}", bool_string(draft.isolate_profile))?;
        Ok(())
    }

    fn get_exec_string(&self, browser: &Browser, codename: &str, draft: &WebAppDraft) -> Result<String> {
        let url = normalize_url(&draft.url)?;
        match browser.browser_type {
            BrowserType::Firefox | BrowserType::FirefoxFlatpak | BrowserType::FirefoxSnap | BrowserType::ZenFlatpak | BrowserType::LibreWolfFlatpak | BrowserType::FloorpFlatpak => {
                let base = match browser.browser_type {
                    BrowserType::Firefox => self.paths.firefox_profiles_dir.clone(),
                    BrowserType::FirefoxFlatpak => self.paths.firefox_flatpak_profiles_dir.clone(),
                    BrowserType::FirefoxSnap => self.paths.firefox_snap_profiles_dir.clone(),
                    BrowserType::ZenFlatpak => self.paths.zen_flatpak_profiles_dir.clone(),
                    BrowserType::LibreWolfFlatpak => self.paths.librewolf_flatpak_profiles_dir.clone(),
                    BrowserType::FloorpFlatpak => self.paths.floorp_flatpak_profiles_dir.clone(),
                    _ => self.paths.firefox_profiles_dir.clone(),
                };
                let profile = base.join(codename);
                if let Some(parent) = profile.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::create_dir_all(&profile)?;
                Ok(format!(
                    "sh -c 'XAPP_FORCE_GTKWINDOW_ICON=\"{}\" {} --class WebApp-{} --name WebApp-{} --profile {} --no-remote{}{} \"{}\"'",
                    draft.icon,
                    browser.exec_path,
                    codename,
                    codename,
                    profile.display(),
                    if draft.privatewindow { " --private-window" } else { "" },
                    if draft.custom_parameters.is_empty() { "".into() } else { format!(" {}", draft.custom_parameters) },
                    url
                ))
            }
            BrowserType::Epiphany => {
                let profile = self.paths.epiphany_profiles_dir.join(format!("org.gnome.Epiphany.WebApp-{codename}"));
                fs::create_dir_all(&profile)?;
                let home = std::env::var("HOME").unwrap_or_default();
                let orig = PathBuf::from(format!("{home}/.local/share/org.gnome.Epiphany.WebApp-{codename}"));
                let _ = fs::remove_file(&orig);
                let _ = symlink(&profile, &orig);
                let extra = if draft.custom_parameters.is_empty() { "".into() } else { format!(" {}", draft.custom_parameters) };
                Ok(format!(
                    "{} --application-mode --profile=\"{}\" \"{}\"{}",
                    browser.exec_path,
                    orig.display(),
                    url,
                    extra
                ))
            }
            BrowserType::Falkon => {
                let mut exec = format!("{} --wmclass=WebApp-{}", browser.exec_path, codename);
                if draft.isolate_profile {
                    exec.push_str(&format!(" --profile={codename}"));
                }
                if draft.privatewindow {
                    exec.push_str(" --private-browsing");
                }
                if !draft.custom_parameters.is_empty() {
                    exec.push(' ');
                    exec.push_str(&draft.custom_parameters);
                }
                exec.push_str(&format!(" --no-remote {url}"));
                Ok(exec)
            }
            BrowserType::Chromium | BrowserType::WaterfoxFlatpak => {
                let mut exec = format!(
                    "{} --app=\"{}\" --class=WebApp-{} --name=WebApp-{}",
                    browser.exec_path, url, codename, codename
                );
                if draft.isolate_profile {
                    let profile = self.paths.profiles_dir.join(codename);
                    exec.push_str(&format!(" --user-data-dir={}", profile.display()));
                }
                if draft.privatewindow {
                    exec.push_str(" --incognito");
                }
                if !draft.custom_parameters.is_empty() {
                    exec.push(' ');
                    exec.push_str(&draft.custom_parameters);
                }
                Ok(exec)
            }
        }
    }

    pub fn delete_webapp(&self, app: &WebApp) -> Result<()> {
        for dir in [
            self.paths.firefox_profiles_dir.join(&app.codename),
            self.paths.firefox_flatpak_profiles_dir.join(&app.codename),
            self.paths.zen_flatpak_profiles_dir.join(&app.codename),
            self.paths.firefox_snap_profiles_dir.join(&app.codename),
            self.paths.profiles_dir.join(&app.codename),
            self.paths.epiphany_profiles_dir.join(format!("org.gnome.Epiphany.WebApp-{}", app.codename)),
            self.paths.falkon_profiles_dir.join(&app.codename),
        ] {
            let _ = fs::remove_dir_all(dir);
        }
        let _ = fs::remove_file(&app.path);
        Ok(())
    }

    pub fn run_webapp(&self, app: &WebApp) -> Result<()> {
        Command::new("sh")
            .arg("-c")
            .arg(&app.exec)
            .spawn()
            .context("failed launching webapp")?;
        Ok(())
    }

    pub fn download_favicons(&self, input_url: &str) -> Result<Vec<PathBuf>> {
        let url = normalize_url(input_url)?;
        let parsed = Url::parse(&url)?;
        let root = format!("{}://{}", parsed.scheme(), parsed.host_str().unwrap_or_default());
        let client = Client::builder().timeout(std::time::Duration::from_secs(4)).build()?;
        let body = client.get(url.clone()).send()?.text()?;
        let doc = Html::parse_document(&body);

        let mut links = vec!["favicon.ico".to_string()];
        let selector = Selector::parse("link[rel],meta[name],meta[property]").unwrap();
        for n in doc.select(&selector) {
            let value = n.value();
            let rel = value.attr("rel").unwrap_or_default().to_lowercase();
            let name = value.attr("name").unwrap_or_default().to_lowercase();
            let property = value.attr("property").unwrap_or_default().to_lowercase();
            if rel.contains("icon") || name.contains("tile") || property == "og:image" {
                if let Some(h) = value.attr("href").or_else(|| value.attr("content")) {
                    links.push(h.to_string());
                }
            }
        }

        fs::create_dir_all(&self.paths.icons_dir)?;
        let mut out = vec![];
        for link in links {
            let resolved = if link.contains("://") { link } else { format!("{root}/{}", link.trim_start_matches('/')) };
            let Ok(resp) = client.get(&resolved).send() else { continue };
            let Ok(bytes) = resp.bytes() else { continue };
            let Ok(img) = image::load_from_memory(&bytes) else { continue };
            let img = resize_if_needed(img);
            let name = sanitize_filename(&resolved);
            let path = self.paths.icons_dir.join(format!("fav-{name}.png"));
            img.save(&path)?;
            out.push(path);
        }
        Ok(out)
    }
}

fn resize_if_needed(img: DynamicImage) -> DynamicImage {
    if img.height() > 256 {
        img.resize(256, 256, image::imageops::FilterType::CatmullRom)
    } else {
        img
    }
}

fn sanitize_filename(s: &str) -> String {
    let re = Regex::new(r"[^a-zA-Z0-9]+$").unwrap();
    let raw = s.replace(|c: char| !c.is_ascii_alphanumeric(), "-");
    re.replace_all(&raw, "").to_string()
}

pub fn normalize_url(url: &str) -> Result<String> {
    let u = url.trim();
    if u.is_empty() {
        return Err(anyhow!("URL is empty"));
    }
    if u.contains("://") {
        Url::parse(u).map(|v| v.to_string()).map_err(Into::into)
    } else {
        Url::parse(&format!("http://{u}")).map(|v| v.to_string()).map_err(Into::into)
    }
}

fn alpha_only(name: &str) -> String {
    let cleaned: String = name.chars().filter(|c| c.is_ascii_alphabetic()).collect();
    if cleaned.is_empty() { "WebApp".into() } else { cleaned }
}

fn random_4_digits() -> String {
    let mut rng = rand::thread_rng();
    let d = Uniform::new_inclusive(0, 9);
    (0..4).map(|_| char::from_digit(rng.sample(d), 10).unwrap()).collect()
}

fn bool_string(v: bool) -> &'static str {
    if v { "true" } else { "false" }
}
