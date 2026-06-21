use ini::Ini;
use crate::config::GameOptions;

pub fn save_to_ini(opts: &GameOptions, path: &str) {
    let mut conf = Ini::new();
    conf.with_section(Some("Texture"))
        .set("LOD_Chr", opts.tex_lod_chr.to_string())
        .set("LOD_Shape", opts.tex_lod_shape.to_string())
        .set("LOD_Terrain", opts.tex_lod_terrain.to_string());
    conf.with_section(Some("Shadow"))
        .set("Use", opts.use_shadow.to_string());
    conf.with_section(Some("ViewPort"))
        .set("Width", opts.view_width.to_string())
        .set("Height", opts.view_height.to_string())
        .set("ColorDepth", opts.view_color_depth.to_string())
        .set("Distance", opts.view_dist.to_string());
    conf.with_section(Some("Sound"))
        .set("Distance", opts.sound_dist.to_string())
        .set("Bgm", opts.sound_bgm.to_string())
        .set("Effect", opts.sound_effect.to_string())
        .set("Duplicate", opts.sound_duplicate.to_string());
    conf.with_section(Some("Effect"))
        .set("Count", opts.effect_count.to_string());
    conf.with_section(Some("Cursor"))
        .set("WindowCursor", opts.window_cursor.to_string());
    conf.with_section(Some("Screen"))
        .set("WindowMode", opts.window_mode.to_string());
    conf.with_section(Some("WeaponEffect"))
        .set("EffectVisible", opts.effect_visible.to_string());
    
    let _ = conf.write_to_file(path);
}
