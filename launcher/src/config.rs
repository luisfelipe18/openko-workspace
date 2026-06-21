use serde::{Deserialize, Serialize};


#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub ftp_path: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ClientConfig {
    pub version: u16,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LauncherConfig {
    pub server: ServerConfig,
    pub client: ClientConfig,
    #[serde(default)]
    pub launcher: LauncherSettings,
    #[serde(default)]
    pub options: GameOptions,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct LauncherSettings {
    pub homepage: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameOptions {
    pub tex_lod_chr: u32,
    pub tex_lod_shape: u32,
    pub tex_lod_terrain: u32,
    pub use_shadow: u32,
    pub view_width: u32,
    pub view_height: u32,
    pub view_color_depth: u32,
    pub view_dist: u32,
    pub sound_dist: u32,
    pub sound_bgm: u32,
    pub sound_effect: u32,
    pub sound_duplicate: u32,
    pub effect_count: u32,
    pub window_cursor: u32,
    pub window_mode: u32,
    pub effect_visible: u32,
}

impl Default for GameOptions {
    fn default() -> Self {
        Self {
            tex_lod_chr: 0,
            tex_lod_shape: 0,
            tex_lod_terrain: 0,
            use_shadow: 1,
            view_width: 1024,
            view_height: 768,
            view_color_depth: 32,
            view_dist: 512,
            sound_dist: 48,
            sound_bgm: 1,
            sound_effect: 1,
            sound_duplicate: 0,
            effect_count: 2000,
            window_cursor: 1,
            window_mode: 0,
            effect_visible: 1,
        }
    }
}

impl LauncherConfig {
    pub fn load(path: &str) -> Result<Self, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| e.to_string())?;
        serde_yaml::from_str(&content)
            .map_err(|e| e.to_string())
    }

    pub fn save(&self, path: &str) -> Result<(), String> {
        let content = serde_yaml::to_string(self).map_err(|e| e.to_string())?;
        std::fs::write(path, content).map_err(|e| e.to_string())?;
        Ok(())
    }
}
