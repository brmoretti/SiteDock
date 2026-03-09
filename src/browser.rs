#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BrowserType {
    Firefox,
    FirefoxFlatpak,
    FirefoxSnap,
    LibreWolfFlatpak,
    WaterfoxFlatpak,
    FloorpFlatpak,
    Chromium,
    Epiphany,
    Falkon,
    ZenFlatpak,
}

#[derive(Clone, Debug)]
pub struct Browser {
    pub browser_type: BrowserType,
    pub name: &'static str,
    pub exec_path: &'static str,
    pub test_path: &'static str,
}

pub fn supported_browsers() -> Vec<Browser> {
    vec![
        Browser { browser_type: BrowserType::Firefox, name: "Firefox", exec_path: "firefox", test_path: "/usr/bin/firefox" },
        Browser { browser_type: BrowserType::Firefox, name: "Firefox ESR", exec_path: "firefox-esr", test_path: "/usr/bin/firefox-esr" },
        Browser { browser_type: BrowserType::FirefoxFlatpak, name: "Firefox (Flatpak)", exec_path: "/var/lib/flatpak/exports/bin/org.mozilla.firefox", test_path: "/var/lib/flatpak/exports/bin/org.mozilla.firefox" },
        Browser { browser_type: BrowserType::FirefoxSnap, name: "Firefox (Snap)", exec_path: "/snap/bin/firefox", test_path: "/snap/bin/firefox" },
        Browser { browser_type: BrowserType::ZenFlatpak, name: "Zen (Flatpak)", exec_path: "/var/lib/flatpak/exports/bin/app.zen_browser.zen", test_path: "/var/lib/flatpak/exports/bin/app.zen_browser.zen" },
        Browser { browser_type: BrowserType::Chromium, name: "Chromium", exec_path: "chromium", test_path: "/usr/bin/chromium" },
        Browser { browser_type: BrowserType::Chromium, name: "Google Chrome", exec_path: "google-chrome-stable", test_path: "/usr/bin/google-chrome-stable" },
        Browser { browser_type: BrowserType::Chromium, name: "Brave", exec_path: "brave-browser", test_path: "/usr/bin/brave-browser" },
        Browser { browser_type: BrowserType::Epiphany, name: "Epiphany", exec_path: "epiphany", test_path: "/usr/bin/epiphany" },
        Browser { browser_type: BrowserType::Falkon, name: "Falkon", exec_path: "falkon", test_path: "/usr/bin/falkon" },
        Browser { browser_type: BrowserType::LibreWolfFlatpak, name: "LibreWolf (Flatpak)", exec_path: "/var/lib/flatpak/exports/bin/io.gitlab.librewolf-community", test_path: "/var/lib/flatpak/exports/bin/io.gitlab.librewolf-community" },
        Browser { browser_type: BrowserType::WaterfoxFlatpak, name: "Waterfox (Flatpak)", exec_path: "/var/lib/flatpak/exports/bin/net.waterfox.waterfox", test_path: "/var/lib/flatpak/exports/bin/net.waterfox.waterfox" },
        Browser { browser_type: BrowserType::FloorpFlatpak, name: "Floorp (Flatpak)", exec_path: "/var/lib/flatpak/exports/bin/one.ablaze.floorp", test_path: "/var/lib/flatpak/exports/bin/one.ablaze.floorp" },
    ]
}
