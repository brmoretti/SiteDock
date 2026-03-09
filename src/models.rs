#[derive(Clone, Debug)]
pub struct WebApp {
    pub path: std::path::PathBuf,
    pub codename: String,
    pub name: String,
    pub desc: String,
    pub icon: String,
    pub exec: String,
    pub web_browser: String,
    pub url: String,
    pub custom_parameters: String,
    pub isolate_profile: bool,
    pub navbar: bool,
    pub privatewindow: bool,
}

#[derive(Clone, Debug)]
pub struct WebAppDraft {
    pub name: String,
    pub desc: String,
    pub url: String,
    pub icon: String,
    pub category: String,
    pub custom_parameters: String,
    pub isolate_profile: bool,
    pub navbar: bool,
    pub privatewindow: bool,
}

impl Default for WebAppDraft {
    fn default() -> Self {
        Self {
            name: String::new(),
            desc: String::new(),
            url: String::new(),
            icon: "web-browser".to_string(),
            category: "WebApps".to_string(),
            custom_parameters: String::new(),
            isolate_profile: true,
            navbar: false,
            privatewindow: false,
        }
    }
}
