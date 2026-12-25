//! One-click looks: a scene plus colours and look settings. Applying a look never
//! touches loop length. The 136 looks stay out of the book until one is used or saved.

use crate::recipe::Recipe;

#[derive(Clone)]
pub struct Preset {
    /// English name.
    pub name: &'static str,
    /// Brazilian Portuguese name.
    pub pt: &'static str,
    pub scene: u32,
    /// [background, accent1, accent2, accent3]
    pub colors: [&'static str; 4],
    pub motion: u32,
    pub brightness: f32,
    pub vignette: f32,
    pub zoom: f32,
    pub seed: f32,
}

impl Preset {
    pub fn apply(&self, r: &mut Recipe) {
        r.scene = self.scene;
        r.colors = self.colors.map(String::from);
        r.motion = self.motion;
        r.brightness = self.brightness;
        r.vignette = self.vignette;
        r.zoom = self.zoom;
        r.seed = self.seed;
    }

    /// The recipe this look starts from: the preset, folded motion, and the paired overlay.
    pub fn recipe(&self) -> Recipe {
        let mut recipe = Recipe::default();
        self.apply(&mut recipe);
        recipe.fold_motion();
        recipe.overlays = default_overlays(recipe.scene);
        recipe.hue = 0.0;
        recipe.sat = 1.0;
        recipe.sanitized()
    }
}

pub const PRESETS: &[Preset] = &[
    // --- Louvozão '26 "Envio" artwork: palette sampled from the art ---
    Preset {
        name: "Envio · Navy Mesh",
        pt: "Envio · Malha marinho",
        scene: 11,
        colors: ["#001b37", "#043454", "#1d5f8a", "#74949c"],
        motion: 1,
        brightness: 0.8,
        vignette: 0.3,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Envio · Deep Clouds",
        pt: "Envio · Nuvens profundas",
        scene: 1,
        colors: ["#001b37", "#043454", "#74949c", "#74c4dc"],
        motion: 1,
        brightness: 0.8,
        vignette: 0.35,
        zoom: 1.0,
        seed: 1.0,
    },
    Preset {
        name: "Envio · Water Aurora",
        pt: "Envio · Aurora das águas",
        scene: 0,
        colors: ["#001b37", "#1d5f8a", "#74c4dc", "#74949c"],
        motion: 1,
        brightness: 0.7,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Envio · Golden Rays",
        pt: "Envio · Raios dourados",
        scene: 4,
        colors: ["#001b37", "#d48c64", "#ec9c6c", "#74c4dc"],
        motion: 1,
        brightness: 0.7,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Envio · Lens Flare",
        pt: "Envio · Reflexo de lente",
        scene: 14,
        colors: ["#001b37", "#ec9c6c", "#d48c64", "#74c4dc"],
        motion: 1,
        brightness: 0.7,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Envio · Dusk Horizon",
        pt: "Envio · Horizonte ao entardecer",
        scene: 6,
        colors: ["#001b37", "#1d5f8a", "#d48c64", "#ec9c6c"],
        motion: 1,
        brightness: 0.75,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Envio · Starry Navy",
        pt: "Envio · Marinho estrelado",
        scene: 5,
        colors: ["#001b37", "#74c4dc", "#dcd4d4", "#d48c64"],
        motion: 1,
        brightness: 0.8,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Envio · Soft Bokeh",
        pt: "Envio · Bokeh suave",
        scene: 2,
        colors: ["#001b37", "#74c4dc", "#d48c64", "#74949c"],
        motion: 1,
        brightness: 0.7,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Envio · Blue Silk",
        pt: "Envio · Seda azul",
        scene: 9,
        colors: ["#001b37", "#043454", "#74949c", "#dcd4d4"],
        motion: 1,
        brightness: 0.8,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Envio · Warm Embers",
        pt: "Envio · Brasas quentes",
        scene: 7,
        colors: ["#001b37", "#d48c64", "#ec9c6c", "#dcd4d4"],
        motion: 1,
        brightness: 0.7,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Envio · Pool Light",
        pt: "Envio · Luz na piscina",
        scene: 12,
        colors: ["#001b37", "#1d5f8a", "#74c4dc", "#dcd4d4"],
        motion: 1,
        brightness: 0.7,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Deep Blue Aurora",
        pt: "Aurora azul profunda",
        scene: 0,
        colors: ["#05081a", "#3b6cff", "#8a4dff", "#2fd0c8"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Violet Clouds",
        pt: "Nuvens violeta",
        scene: 1,
        colors: ["#0a0614", "#5b3cc4", "#c44fa0", "#f2a65a"],
        motion: 1,
        brightness: 0.55,
        vignette: 0.4,
        zoom: 1.0,
        seed: 2.0,
    },
    Preset {
        name: "Night Bokeh",
        pt: "Bokeh noturno",
        scene: 2,
        colors: ["#03040c", "#ffd9a0", "#ff9d5c", "#7aa8ff"],
        motion: 1,
        brightness: 0.7,
        vignette: 0.4,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Ocean Waves",
        pt: "Ondas do mar",
        scene: 3,
        colors: ["#020a14", "#1e8fff", "#2fd0c8", "#a8f0ff"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Emerald Aurora",
        pt: "Aurora esmeralda",
        scene: 0,
        colors: ["#03100b", "#1e8c5a", "#3fc28a", "#b8f0c8"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.35,
        zoom: 1.0,
        seed: 3.0,
    },
    Preset {
        name: "Royal Aurora",
        pt: "Aurora real",
        scene: 0,
        colors: ["#0a0514", "#5b2c9e", "#8a4dff", "#d6b8ff"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.4,
        zoom: 1.2,
        seed: 7.0,
    },
    Preset {
        name: "Golden Clouds",
        pt: "Nuvens douradas",
        scene: 1,
        colors: ["#0c0804", "#c8902a", "#f0c060", "#ffe6a8"],
        motion: 1,
        brightness: 0.5,
        vignette: 0.4,
        zoom: 1.0,
        seed: 5.0,
    },
    Preset {
        name: "Grey Mist",
        pt: "Névoa cinza",
        scene: 1,
        colors: ["#070707", "#505050", "#9a9a9a", "#e0e0e0"],
        motion: 1,
        brightness: 0.5,
        vignette: 0.35,
        zoom: 0.8,
        seed: 11.0,
    },
    Preset {
        name: "Christmas Lights",
        pt: "Luzes de Natal",
        scene: 2,
        colors: ["#080505", "#b0222a", "#2e8b57", "#f2d08a"],
        motion: 1,
        brightness: 0.65,
        vignette: 0.4,
        zoom: 1.0,
        seed: 4.0,
    },
    Preset {
        name: "Rose Bokeh",
        pt: "Bokeh rosa",
        scene: 2,
        colors: ["#12060a", "#c4507a", "#f08aa8", "#ffd0dc"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.4,
        zoom: 1.3,
        seed: 9.0,
    },
    Preset {
        name: "Golden Waves",
        pt: "Ondas douradas",
        scene: 3,
        colors: ["#0c0804", "#c8902a", "#f0c060", "#ffe6a8"],
        motion: 1,
        brightness: 0.55,
        vignette: 0.35,
        zoom: 1.0,
        seed: 2.0,
    },
    Preset {
        name: "Golden Rays",
        pt: "Raios dourados",
        scene: 4,
        colors: ["#0c0804", "#c8902a", "#f0c060", "#ffe6a8"],
        motion: 1,
        brightness: 0.65,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Heavenly Light",
        pt: "Luz celestial",
        scene: 4,
        colors: ["#060a12", "#8fb4d8", "#d8e8f5", "#ffffff"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.35,
        zoom: 1.0,
        seed: 3.0,
    },
    Preset {
        name: "Dawn Rays",
        pt: "Raios da alvorada",
        scene: 4,
        colors: ["#0d0612", "#e0663a", "#f2a65a", "#ffd59a"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.4,
        zoom: 1.0,
        seed: 6.0,
    },
    Preset {
        name: "Silent Night",
        pt: "Noite feliz",
        scene: 5,
        colors: ["#03060f", "#1f4fa8", "#3b6cff", "#9cc3ff"],
        motion: 1,
        brightness: 0.7,
        vignette: 0.3,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Royal Stars",
        pt: "Estrelas reais",
        scene: 5,
        colors: ["#0a0514", "#5b2c9e", "#8a4dff", "#d6b8ff"],
        motion: 1,
        brightness: 0.7,
        vignette: 0.35,
        zoom: 1.0,
        seed: 5.0,
    },
    Preset {
        name: "Sunrise",
        pt: "Nascer do sol",
        scene: 6,
        colors: ["#0d0612", "#e0663a", "#f2a65a", "#ffd59a"],
        motion: 1,
        brightness: 0.65,
        vignette: 0.3,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Rose Dusk",
        pt: "Entardecer rosado",
        scene: 6,
        colors: ["#0a0612", "#6a3d9a", "#c06c9e", "#f0c8d8"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.3,
        zoom: 1.0,
        seed: 4.0,
    },
    Preset {
        name: "Easter Dawn",
        pt: "Alvorada de Páscoa",
        scene: 6,
        colors: ["#0e0a10", "#c88a6a", "#f2b880", "#fff4e0"],
        motion: 1,
        brightness: 0.65,
        vignette: 0.3,
        zoom: 1.0,
        seed: 8.0,
    },
    Preset {
        name: "Pentecost Fire",
        pt: "Fogo de Pentecostes",
        scene: 7,
        colors: ["#120404", "#b8261e", "#ff6a2a", "#ffb347"],
        motion: 1,
        brightness: 0.7,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Golden Embers",
        pt: "Brasas douradas",
        scene: 7,
        colors: ["#0c0804", "#c8902a", "#f0c060", "#ffe6a8"],
        motion: 1,
        brightness: 0.65,
        vignette: 0.35,
        zoom: 1.0,
        seed: 3.0,
    },
    Preset {
        name: "Christmas Snow",
        pt: "Neve de Natal",
        scene: 8,
        colors: ["#060a12", "#8fb4d8", "#d8e8f5", "#ffffff"],
        motion: 1,
        brightness: 0.7,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Golden Dust",
        pt: "Poeira dourada",
        scene: 8,
        colors: ["#0c0804", "#c8902a", "#f0c060", "#ffe6a8"],
        motion: 1,
        brightness: 0.65,
        vignette: 0.35,
        zoom: 1.0,
        seed: 4.0,
    },
    Preset {
        name: "Royal Silk",
        pt: "Seda real",
        scene: 9,
        colors: ["#0a0514", "#5b2c9e", "#8a4dff", "#d6b8ff"],
        motion: 1,
        brightness: 0.75,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Gold Silk",
        pt: "Seda de ouro",
        scene: 9,
        colors: ["#0c0804", "#c8902a", "#f0c060", "#ffe6a8"],
        motion: 1,
        brightness: 0.55,
        vignette: 0.35,
        zoom: 1.0,
        seed: 2.0,
    },
    Preset {
        name: "Rose Silk",
        pt: "Seda rosa",
        scene: 9,
        colors: ["#12060a", "#c4507a", "#f08aa8", "#ffd0dc"],
        motion: 1,
        brightness: 0.55,
        vignette: 0.35,
        zoom: 1.2,
        seed: 5.0,
    },
    Preset {
        name: "Lava Lamp",
        pt: "Luminária de lava",
        scene: 10,
        colors: ["#120404", "#b8261e", "#ff6a2a", "#ffb347"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Deep Sea Glow",
        pt: "Brilho do mar profundo",
        scene: 10,
        colors: ["#020c10", "#0f7c86", "#2fd0c8", "#a8f0ff"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.35,
        zoom: 1.0,
        seed: 3.0,
    },
    Preset {
        name: "Morning Mesh",
        pt: "Malha da manhã",
        scene: 11,
        colors: ["#120812", "#ff7a45", "#d0508a", "#ffc070"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.3,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Emerald Mesh",
        pt: "Malha esmeralda",
        scene: 11,
        colors: ["#03100b", "#1e8c5a", "#0f7c86", "#3fc28a"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.3,
        zoom: 1.0,
        seed: 2.0,
    },
    Preset {
        name: "Advent Mesh",
        pt: "Malha do Advento",
        scene: 11,
        colors: ["#0a0612", "#6a3d9a", "#3b2c8e", "#c06c9e"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.3,
        zoom: 1.0,
        seed: 5.0,
    },
    Preset {
        name: "Still Waters",
        pt: "Águas tranquilas",
        scene: 12,
        colors: ["#020c10", "#0f7c86", "#2fd0c8", "#a8f0ff"],
        motion: 1,
        brightness: 0.65,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Golden Pool",
        pt: "Piscina dourada",
        scene: 12,
        colors: ["#0c0804", "#c8902a", "#f0c060", "#ffe6a8"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.35,
        zoom: 1.0,
        seed: 3.0,
    },
    Preset {
        name: "Rose Window",
        pt: "Rosácea",
        scene: 13,
        colors: ["#0a0612", "#6a3d9a", "#c06c9e", "#f0c8d8"],
        motion: 1,
        brightness: 0.65,
        vignette: 0.3,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Golden Mandala",
        pt: "Mandala dourada",
        scene: 13,
        colors: ["#0c0804", "#c8902a", "#f0c060", "#ffe6a8"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.3,
        zoom: 1.0,
        seed: 2.0,
    },
    Preset {
        name: "Warm Leaks",
        pt: "Luz vazada quente",
        scene: 14,
        colors: ["#0d0612", "#ff6a3a", "#ffb050", "#ff8fb0"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.3,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Cool Leaks",
        pt: "Luz vazada fria",
        scene: 14,
        colors: ["#03060f", "#1f4fa8", "#2fd0c8", "#9cc3ff"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.3,
        zoom: 1.0,
        seed: 3.0,
    },
    Preset {
        name: "Violet Nebula",
        pt: "Nebulosa violeta",
        scene: 15,
        colors: ["#0a0514", "#5b2c9e", "#c44fa0", "#7aa8ff"],
        motion: 1,
        brightness: 0.65,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Ocean Nebula",
        pt: "Nebulosa oceânica",
        scene: 15,
        colors: ["#020a14", "#1e8fff", "#2fd0c8", "#a8f0ff"],
        motion: 1,
        brightness: 0.65,
        vignette: 0.35,
        zoom: 1.0,
        seed: 4.0,
    },
    Preset {
        name: "Forest Contours",
        pt: "Contornos da floresta",
        scene: 16,
        colors: ["#03100b", "#1e8c5a", "#3fc28a", "#b8f0c8"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Graphite Lines",
        pt: "Linhas de grafite",
        scene: 16,
        colors: ["#070707", "#505050", "#9a9a9a", "#e0e0e0"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.35,
        zoom: 1.0,
        seed: 3.0,
    },
    Preset {
        name: "Blue Constellation",
        pt: "Constelação azul",
        scene: 17,
        colors: ["#03060f", "#1f4fa8", "#3b6cff", "#9cc3ff"],
        motion: 1,
        brightness: 0.65,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Golden Constellation",
        pt: "Constelação dourada",
        scene: 17,
        colors: ["#0c0804", "#c8902a", "#f0c060", "#ffe6a8"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.35,
        zoom: 1.0,
        seed: 2.0,
    },
    Preset {
        name: "Cathedral Glass",
        pt: "Vitral de catedral",
        scene: 18,
        colors: ["#06060c", "#b0222a", "#2a5cb8", "#e0a830"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Advent Glass",
        pt: "Vitral do Advento",
        scene: 18,
        colors: ["#0a0612", "#6a3d9a", "#3b2c8e", "#c06c9e"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.35,
        zoom: 1.0,
        seed: 3.0,
    },
    Preset {
        name: "Teal Ripples",
        pt: "Ondulações turquesa",
        scene: 19,
        colors: ["#020c10", "#0f7c86", "#2fd0c8", "#a8f0ff"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.35,
        zoom: 1.0,
        seed: 0.0,
    },
    Preset {
        name: "Silver Ripples",
        pt: "Ondulações prateadas",
        scene: 19,
        colors: ["#070707", "#505050", "#9a9a9a", "#e0e0e0"],
        motion: 1,
        brightness: 0.6,
        vignette: 0.35,
        zoom: 1.0,
        seed: 2.0,
    },
    Preset {
        name: "Joy · Golden Morning",
        pt: "Joy · Manhã dourada",
        scene: 4,
        colors: ["#2a0f1e", "#ff9f43", "#ffd36e", "#ff6f61"],
        motion: 1,
        brightness: 0.85,
        vignette: 0.3,
        zoom: 1.0,
        seed: 3.0,
    },
    Preset {
        name: "Joy · Sunny Sky Clouds",
        pt: "Joy · Nuvens de céu ensolarado",
        scene: 1,
        colors: ["#0b2a5b", "#ffc93c", "#ffe9a8", "#4fc3f7"],
        motion: 1,
        brightness: 0.85,
        vignette: 0.3,
        zoom: 1.0,
        seed: 2.0,
    },
    Preset {
        name: "Joy · Spring Bokeh",
        pt: "Joy · Bokeh de primavera",
        scene: 2,
        colors: ["#06301f", "#7bd88f", "#d9f99d", "#fde68a"],
        motion: 1,
        brightness: 0.8,
        vignette: 0.35,
        zoom: 1.0,
        seed: 5.0,
    },
    Preset {
        name: "Joy · Coral Waves",
        pt: "Joy · Ondas coral",
        scene: 3,
        colors: ["#0a2a43", "#ff7f6e", "#ffb88c", "#2ec4b6"],
        motion: 1,
        brightness: 0.8,
        vignette: 0.3,
        zoom: 1.0,
        seed: 1.0,
    },
    Preset {
        name: "Joy · Celebration Leaks",
        pt: "Joy · Luz vazada festiva",
        scene: 14,
        colors: ["#1a0b3d", "#ff4fa3", "#ffcf3f", "#3ec9ff"],
        motion: 1,
        brightness: 0.85,
        vignette: 0.3,
        zoom: 1.0,
        seed: 4.0,
    },
    Preset {
        name: "Joy · Peach Silk",
        pt: "Joy · Seda pêssego",
        scene: 9,
        colors: ["#3a1030", "#ff9aa2", "#ffd1a9", "#ffe9c7"],
        motion: 1,
        brightness: 0.85,
        vignette: 0.3,
        zoom: 1.0,
        seed: 2.0,
    },
    Preset {
        name: "Joy · Tropical Caustics",
        pt: "Joy · Reflexos tropicais",
        scene: 12,
        colors: ["#002b36", "#00d2a8", "#ffd23f", "#ff6b6b"],
        motion: 1,
        brightness: 0.8,
        vignette: 0.3,
        zoom: 1.0,
        seed: 6.0,
    },
    Preset {
        name: "Joy · Sky Blue Mesh",
        pt: "Joy · Malha azul-celeste",
        scene: 11,
        colors: ["#0a3d8f", "#5ec8ff", "#cfeeff", "#ffe27a"],
        motion: 1,
        brightness: 0.85,
        vignette: 0.25,
        zoom: 1.0,
        seed: 3.0,
    },
    Preset {
        name: "Joy · Lavender Aurora",
        pt: "Joy · Aurora lavanda",
        scene: 0,
        colors: ["#1c1247", "#b794f6", "#f9a8d4", "#fde68a"],
        motion: 1,
        brightness: 0.8,
        vignette: 0.3,
        zoom: 1.0,
        seed: 7.0,
    },
    Preset {
        name: "Joy · Fresh Mint Ripples",
        pt: "Joy · Ondulações de menta",
        scene: 19,
        colors: ["#053b3f", "#5eead4", "#a7f3d0", "#fef3c7"],
        motion: 1,
        brightness: 0.8,
        vignette: 0.3,
        zoom: 1.0,
        seed: 2.0,
    },
    Preset {
        name: "Joy · Warm Glow Embers",
        pt: "Joy · Brasas de brilho quente",
        scene: 7,
        colors: ["#3b1305", "#ff8a3d", "#ffc15e", "#fff1c1"],
        motion: 1,
        brightness: 0.85,
        vignette: 0.3,
        zoom: 1.0,
        seed: 8.0,
    },
    Preset {
        name: "Joy · Royal Gold Mandala",
        pt: "Joy · Mandala de ouro real",
        scene: 13,
        colors: ["#0d1033", "#4a5be0", "#ffd166", "#fff3c4"],
        motion: 1,
        brightness: 0.85,
        vignette: 0.3,
        zoom: 1.0,
        seed: 1.0,
    },
    Preset {
        name: "Joy · Sunrise Horizon",
        pt: "Joy · Horizonte do amanhecer",
        scene: 6,
        colors: ["#2a0f1e", "#ff9f43", "#ffd36e", "#ff6f61"],
        motion: 1,
        brightness: 0.85,
        vignette: 0.3,
        zoom: 1.0,
        seed: 4.0,
    },
    Preset {
        name: "Joy · Confetti Snow",
        pt: "Joy · Neve de confete",
        scene: 8,
        colors: ["#0a3d8f", "#5ec8ff", "#ffe27a", "#ff9aa2"],
        motion: 1,
        brightness: 0.85,
        vignette: 0.3,
        zoom: 1.0,
        seed: 9.0,
    },
    Preset {
        name: "Joy · Rainbow Glass",
        pt: "Joy · Vitral arco-íris",
        scene: 18,
        colors: ["#1a0b3d", "#ff4fa3", "#ffcf3f", "#3ec9ff"],
        motion: 1,
        brightness: 0.8,
        vignette: 0.3,
        zoom: 1.0,
        seed: 3.0,
    },
    Preset {
        name: "Joy · Sunbeam Lava",
        pt: "Joy · Lava de raios de sol",
        scene: 10,
        colors: ["#3b1305", "#ff8a3d", "#ffc15e", "#fff1c1"],
        motion: 1,
        brightness: 0.85,
        vignette: 0.3,
        zoom: 1.0,
        seed: 5.0,
    },
];

/// Hand-tuned presets plus one generated preset for every scene that has none (pack scenes),
/// cycling through the happy palettes so each new scene gets a decent first look.
/// Built-in pairings: looks on these scenes come with a sparse overlay that suits them.
const PAIRS: &[(&str, &str)] = &[
    ("Golden Hills", "Sun Glitter"),
    ("Meadow", "Dandelions"),
    ("Aurora", "Starfield"),
    ("Nebula", "Starfield"),
    ("Ocean Swells", "Sun Glitter"),
    ("Horizon", "Fireflies"),
    ("Marbled Ink", "Glitter Rise"),
    ("Liquid Plasma", "Fireflies Swarm"),
    ("Watercolor", "Petals"),
    ("Sunbeams", "Bokeh"),
    ("Silk", "Glitter Rise"),
    ("Mesh Gradient", "Bokeh"),
];

/// The overlays a look on `scene` starts with (usually none).
pub fn default_overlays(scene: u32) -> Vec<crate::recipe::Overlay> {
    let names = &*crate::recipe::SCENES;
    let find = |n: &str| names.iter().position(|x| *x == n).map(|i| i as u32);
    PAIRS
        .iter()
        .filter(|(base, _)| find(base) == Some(scene))
        .filter_map(|(_, ov)| find(ov))
        .map(|scene| crate::recipe::Overlay {
            scene,
            amount: 0.55,
            ..Default::default()
        })
        .collect()
}

pub fn all() -> &'static [Preset] {
    static ALL: std::sync::LazyLock<Vec<Preset>> = std::sync::LazyLock::new(|| {
        let mut v = PRESETS.to_vec();
        for (i, name) in crate::recipe::SCENES.iter().enumerate() {
            if v.iter().any(|p| p.scene == i as u32) {
                continue;
            }
            let pal = &crate::palette::PALETTES[4 + i % (crate::palette::PALETTES.len() - 4)];
            v.push(Preset {
                name: Box::leak(format!("{name} · {}", pal.en).into_boxed_str()),
                pt: Box::leak(format!("{name} · {}", pal.pt).into_boxed_str()),
                scene: i as u32,
                colors: pal.colors,
                motion: 1,
                brightness: 0.8,
                vignette: 0.3,
                zoom: 1.0,
                seed: (i % 7) as f32,
            });
        }
        v
    });
    &ALL
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::{SCENES, parse_hex};

    #[test]
    fn presets_are_valid_and_unique() {
        assert_eq!(all().len(), 136);
        let mut names = std::collections::HashSet::new();
        for p in all() {
            assert!(names.insert(p.name), "duplicate preset name {}", p.name);
            assert!(
                (p.scene as usize) < SCENES.len(),
                "{}: bad scene index",
                p.name
            );
            assert!(
                p.colors.iter().all(|c| parse_hex(c).is_some()),
                "{}: bad color",
                p.name
            );
            let mut r = Recipe::default();
            p.apply(&mut r);
            let s = r.clone().sanitized();
            assert_eq!(
                (s.motion, s.zoom, s.seed),
                (r.motion, r.zoom, r.seed),
                "{}: value out of range",
                p.name
            );
            assert!(
                (s.brightness - r.brightness).abs() < 1e-6
                    && (s.vignette - r.vignette).abs() < 1e-6,
                "{}: out of range",
                p.name
            );
        }
    }

    #[test]
    fn portuguese_names_are_unique_translated_and_fit_a_tile() {
        let mut names = std::collections::HashSet::new();
        for p in all() {
            assert!(names.insert(p.pt), "duplicate Portuguese name {}", p.pt);
            if crate::palette::PALETTES
                .iter()
                .any(|palette| palette.colors == p.colors)
            {
                continue;
            }
            // No name is the same word in both languages today.
            assert_ne!(p.pt, p.name, "{}: not translated", p.name);
            for name in [p.pt, p.name] {
                assert!(name.chars().count() <= 34, "too long for a tile: {name}");
            }
        }
    }

    #[test]
    fn every_scene_is_used_by_some_preset() {
        for i in 0..SCENES.len() as u32 {
            assert!(
                all().iter().any(|p| p.scene == i),
                "scene {} ({}) has no preset",
                i,
                SCENES[i as usize]
            );
        }
    }
}

#[cfg(test)]
mod pair_tests {
    use super::*;

    #[test]
    fn every_pairing_names_real_scenes() {
        let names = &*crate::recipe::SCENES;
        for (base, ov) in PAIRS {
            assert!(names.contains(base), "unknown base scene {base}");
            assert!(names.contains(ov), "unknown overlay scene {ov}");
        }
        let hills = names.iter().position(|n| *n == "Golden Hills").unwrap() as u32;
        assert_eq!(default_overlays(hills).len(), 1);
    }
}
