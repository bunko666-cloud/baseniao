//! 16 Curated Visualization Themes across 4 Categories for baseniao (八色鳥).
//!
//! Categories:
//!   - pitta (4): pitta_nympha, pitta_rainbow, pitta_blue_winged, pitta_banded
//!   - seaborn (4): seaborn_deep, seaborn_muted, seaborn_pastel, seaborn_dark
//!   - scientific (2): okabe_ito, viridis
//!   - japanese (6): washi, ukiyoe, matcha, aizome, sakura, sumi

use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamError(pub String);

pub type Result<T> = std::result::Result<T, ParamError>;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    pub category: &'static str,
    pub display_name: &'static str,
    pub background: &'static str,
    pub plot_bg: &'static str,
    pub fg: &'static str,
    pub muted: &'static str,
    pub grid: &'static str,
    pub axis: &'static str,
    pub palette: [&'static str; 8],
    pub gradient: [&'static str; 5],
}

pub const THEMES: &[Theme] = &[
    // =========================================================================
    // Category 1: Pitta (八色鳥羽色, 4 themes)
    // =========================================================================
    Theme {
        name: "pitta_nympha",
        category: "pitta",
        display_name: "Taiwan Fairy Pitta (仙八色鶇)",
        background: "#FCFBF7",
        plot_bg: "#F6F3EA",
        fg: "#1B2420",
        muted: "#5C6860",
        grid: "#E3DDD0",
        axis: "#8A8475",
        palette: [
            "#1B8A5A", // Emerald wing green
            "#1D6FA5", // Cobalt/peacock blue
            "#D63B3B", // Crimson belly red
            "#9C5A2B", // Chestnut crown brown
            "#0097A7", // Turquoise shoulder patch
            "#D49B27", // Warm buff ochre
            "#2B2D42", // Obsidian eye-stripe
            "#6B8E23", // Moss olive
        ],
        gradient: ["#F6F3EA", "#A8DFC4", "#28A078", "#1D6FA5", "#14385A"],
    },
    Theme {
        name: "pitta_rainbow",
        category: "pitta",
        display_name: "Rainbow Pitta (彩虹八色鳥)",
        background: "#12151C",
        plot_bg: "#191E28",
        fg: "#F3F5F8",
        muted: "#9AA5B8",
        grid: "#2A3242",
        axis: "#4E5A70",
        palette: [
            "#10B981", // Jewel emerald
            "#06B6D4", // Bright cyan
            "#F43F5E", // Vivid crimson
            "#F59E0B", // Radiant gold
            "#8B5CF6", // Iridescent violet
            "#38BDF8", // Sky turquoise
            "#FB7185", // Coral rose
            "#A3E635", // Lime sheen
        ],
        gradient: ["#191E28", "#0F4C5C", "#06B6D4", "#10B981", "#FDE047"],
    },
    Theme {
        name: "pitta_blue_winged",
        category: "pitta",
        display_name: "Blue-winged Pitta (藍翅八色鳥)",
        background: "#FFFFFF",
        plot_bg: "#F4F8FC",
        fg: "#13293D",
        muted: "#587085",
        grid: "#DCE6F1",
        axis: "#8CA3B8",
        palette: [
            "#0057B8", // Electric cobalt blue
            "#D9822B", // Warm buff ochre
            "#189A63", // Forest emerald
            "#D63230", // Crimson undertail
            "#2CA6A4", // Teal sheen
            "#6B4E71", // Dusk plum
            "#1F2937", // Velvet black
            "#E0A82E", // Sunlit gold
        ],
        gradient: ["#F4F8FC", "#9BC7F0", "#3581D8", "#0057B8", "#0A2A5E"],
    },
    Theme {
        name: "pitta_banded",
        category: "pitta",
        display_name: "Banded Pitta (斑紋八色鳥)",
        background: "#FBF8F1",
        plot_bg: "#F4EDE0",
        fg: "#2A211B",
        muted: "#705D4F",
        grid: "#E4D7C3",
        axis: "#9D8873",
        palette: [
            "#D98A16", // Amber gold breast
            "#283D70", // Deep indigo tail
            "#4A3528", // Charcoal brown stripe
            "#C44E34", // Terracotta rust
            "#3D7A68", // Forest teal
            "#8F5C38", // Cinnamon bark
            "#E6B84C", // Warm saffron
            "#6B5B7B", // Muted slate violet
        ],
        gradient: ["#F4EDE0", "#F0C875", "#D98A16", "#A14A2A", "#283D70"],
    },

    // =========================================================================
    // Category 2: Modern Data-Viz — Seaborn (4 themes)
    // =========================================================================
    Theme {
        name: "seaborn_deep",
        category: "seaborn",
        display_name: "Seaborn Deep",
        background: "#FFFFFF",
        plot_bg: "#EAEAF2",
        fg: "#262626",
        muted: "#595959",
        grid: "#FFFFFF",
        axis: "#CCCCCC",
        palette: [
            "#4C72B0",
            "#DD8452",
            "#55A868",
            "#C44E52",
            "#8172B3",
            "#937860",
            "#DA8BC3",
            "#8C8C8C",
        ],
        gradient: ["#EAEAF2", "#9EB8DC", "#4C72B0", "#304C7A", "#192845"],
    },
    Theme {
        name: "seaborn_muted",
        category: "seaborn",
        display_name: "Seaborn Muted",
        background: "#FFFFFF",
        plot_bg: "#F5F6FA",
        fg: "#2B2D42",
        muted: "#646A7C",
        grid: "#E2E5EE",
        axis: "#B8BECD",
        palette: [
            "#4878D0",
            "#EE854A",
            "#6ACC64",
            "#D65F5F",
            "#956CB4",
            "#8C613C",
            "#DC7EC0",
            "#797979",
        ],
        gradient: ["#F5F6FA", "#A9C4EC", "#4878D0", "#3B5998", "#1E3050"],
    },
    Theme {
        name: "seaborn_pastel",
        category: "seaborn",
        display_name: "Seaborn Pastel",
        background: "#FFFFFF",
        plot_bg: "#FAFBFD",
        fg: "#333842",
        muted: "#6F7785",
        grid: "#E8ECF2",
        axis: "#C5CCD6",
        palette: [
            "#7BA7E1",
            "#F4A574",
            "#7ED194",
            "#EF8A8C",
            "#B59CE0",
            "#C4A088",
            "#F2A6D5",
            "#A8ADB5",
        ],
        gradient: ["#FAFBFD", "#D7E6FA", "#9DC0EE", "#6899D9", "#3B6EA8"],
    },
    Theme {
        name: "seaborn_dark",
        category: "seaborn",
        display_name: "Seaborn Dark",
        background: "#181B22",
        plot_bg: "#212630",
        fg: "#ECEFF4",
        muted: "#9AA4B2",
        grid: "#313846",
        axis: "#545E72",
        palette: [
            "#5E97F6",
            "#F6A65E",
            "#63C784",
            "#EB6B6B",
            "#A98BE8",
            "#C79F7B",
            "#F094D4",
            "#A0A8B8",
        ],
        gradient: ["#212630", "#2B4C7E", "#5E97F6", "#88C0D0", "#ECEFF4"],
    },

    // =========================================================================
    // Category 3: Modern Data-Viz — Scientific (2 themes)
    // =========================================================================
    Theme {
        name: "okabe_ito",
        category: "scientific",
        display_name: "Okabe-Ito (Colorblind-Safe)",
        background: "#FFFFFF",
        plot_bg: "#FAFAFA",
        fg: "#1A1A1A",
        muted: "#5A5A5A",
        grid: "#E5E5E5",
        axis: "#999999",
        palette: [
            "#0072B2", // Blue
            "#E69F00", // Orange
            "#009E73", // Bluish green
            "#D55E00", // Vermilion
            "#CC79A7", // Reddish purple
            "#56B4E9", // Sky blue
            "#F0E442", // Yellow
            "#333333", // Charcoal
        ],
        gradient: ["#FAFAFA", "#A8D5F0", "#56B4E9", "#0072B2", "#003B5C"],
    },
    Theme {
        name: "viridis",
        category: "scientific",
        display_name: "Viridis (Perceptually Uniform)",
        background: "#FFFFFF",
        plot_bg: "#F8F9FA",
        fg: "#1F242D",
        muted: "#5C6470",
        grid: "#E4E7EC",
        axis: "#9AA2AE",
        palette: [
            "#440154",
            "#3B528B",
            "#21918C",
            "#5EC962",
            "#D8C928",
            "#482878",
            "#2C728E",
            "#95D840",
        ],
        gradient: ["#440154", "#3B528B", "#21918C", "#5EC962", "#FDE725"],
    },

    // =========================================================================
    // Category 4: Japanese Aesthetics (日系美學, 6 themes)
    // =========================================================================
    Theme {
        name: "washi",
        category: "japanese",
        display_name: "Washi (和紙)",
        background: "#FAF7F0",
        plot_bg: "#F4EFE3",
        fg: "#2B2926",
        muted: "#6E675E",
        grid: "#E5DEC9",
        axis: "#9E9484",
        palette: [
            "#C83E2B", // Shu-iro (vermilion)
            "#2B4C7E", // Ai-iro (indigo)
            "#5B7A4A", // Koke-iro (moss green)
            "#D49A2A", // Yamabuki (kerria gold)
            "#7B506F", // Umezome (plum)
            "#3E7C87", // Asagi (pale teal)
            "#8C6239", // Kitsune (fox brown)
            "#595857", // Sumi (ink gray)
        ],
        gradient: ["#F4EFE3", "#E8C39E", "#D67D5C", "#C83E2B", "#6B1D14"],
    },
    Theme {
        name: "ukiyoe",
        category: "japanese",
        display_name: "Ukiyo-e (浮世繪)",
        background: "#F6EFE1",
        plot_bg: "#EFE5D1",
        fg: "#1E2530",
        muted: "#5E5A50",
        grid: "#DDD0B8",
        axis: "#8E816D",
        palette: [
            "#1B4965", // Bero-ai (Prussian blue)
            "#B83A2D", // Akane (madder red)
            "#4A8B8C", // Asagi (teal)
            "#C9963B", // Karashi (ochre yellow)
            "#6A4C6B", // Edo-murasaki (Edo purple)
            "#5B7F5E", // Tokiwa (evergreen)
            "#D17A47", // Kaki (persimmon)
            "#3D3B38", // Sumi-kuro
        ],
        gradient: ["#EFE5D1", "#9FC2C2", "#4A8B8C", "#1B4965", "#0E2438"],
    },
    Theme {
        name: "matcha",
        category: "japanese",
        display_name: "Matcha (抹茶侘寂)",
        background: "#F7F8F3",
        plot_bg: "#EEF1E6",
        fg: "#242E22",
        muted: "#5F6B5B",
        grid: "#DCE3D1",
        axis: "#919E88",
        palette: [
            "#5A7D43", // Uji matcha
            "#8F6642", // Hojicha roasted tea
            "#3B5E4F", // Deep cedar
            "#C29B48", // Genmai toasted rice
            "#7D9B69", // Young leaf
            "#A85A4B", // Raku clay
            "#4F6D7A", // Stone basin
            "#6B6E58", // Mossy rock
        ],
        gradient: ["#EEF1E6", "#C0D4A7", "#85AD65", "#5A7D43", "#2B4223"],
    },
    Theme {
        name: "aizome",
        category: "japanese",
        display_name: "Aizome (藍染)",
        background: "#F8FAFC",
        plot_bg: "#EFF4F9",
        fg: "#132238",
        muted: "#526680",
        grid: "#D8E3EE",
        axis: "#879CB5",
        palette: [
            "#1B3B6F", // Kachiiro (deep indigo)
            "#2E5A88", // Hanada (classic indigo)
            "#4B7FB0", // Asagi-ai (medium blue)
            "#78A5CC", // Mizuasagi (water blue)
            "#112545", // Tomekon (midnight indigo)
            "#9EC1DF", // Kamenozoki (pale dye)
            "#3B6E8C", // Nando (slate indigo)
            "#5F89A8", // Ainezu (indigo gray)
        ],
        gradient: ["#EFF4F9", "#B4CFE8", "#6194C4", "#27538A", "#102542"],
    },
    Theme {
        name: "sakura",
        category: "japanese",
        display_name: "Sakura (櫻吹雪)",
        background: "#FFF9FA",
        plot_bg: "#FDF1F4",
        fg: "#33262B",
        muted: "#7A636C",
        grid: "#F0DCE2",
        axis: "#B89BA4",
        palette: [
            "#D96B8A", // Yaezakura pink
            "#7B5E7B", // Twilight mauve
            "#6A8E6B", // Yanagi willow green
            "#E89AB0", // Somei-yoshino blossom
            "#546A8F", // Spring dusk blue
            "#C98A6B", // Cherry bark
            "#B34D6E", // Deep peony
            "#8F7A82", // Blossom shadow
        ],
        gradient: ["#FDF1F4", "#F7CBD7", "#E68EA8", "#C85579", "#782442"],
    },
    Theme {
        name: "sumi",
        category: "japanese",
        display_name: "Sumi (水墨朱印)",
        background: "#FAFAF8",
        plot_bg: "#F2F2EE",
        fg: "#1A1A1A",
        muted: "#636360",
        grid: "#DFDFD9",
        axis: "#8E8E88",
        palette: [
            "#C63228", // Hanko vermilion seal accent
            "#2B2B2B", // Deep sumi ink
            "#595959", // Medium wash
            "#858580", // Mist wash
            "#3F3F3C", // Charcoal stroke
            "#A8A8A2", // Pale rice wash
            "#9E2A22", // Dark seal crimson
            "#6E6E6A", // Stone gray
        ],
        gradient: ["#F2F2EE", "#C9C9C3", "#8E8E88", "#4A4A46", "#1A1A1A"],
    },
];

pub fn get_theme(name: &str) -> Result<&'static Theme> {
    let key = name.trim().to_ascii_lowercase();
    THEMES
        .iter()
        .find(|t| t.name == key)
        .ok_or_else(|| {
            let valid: Vec<&str> = THEMES.iter().map(|t| t.name).collect();
            ParamError(format!(
                "unknown theme '{}'; valid themes: {}",
                name,
                valid.join(", ")
            ))
        })
}

pub fn theme_to_json(t: &Theme) -> Value {
    json!({
        "name": t.name,
        "category": t.category,
        "display_name": t.display_name,
        "background": t.background,
        "plot_bg": t.plot_bg,
        "fg": t.fg,
        "muted": t.muted,
        "grid": t.grid,
        "axis": t.axis,
        "palette": t.palette,
        "gradient": t.gradient,
    })
}

pub fn all_themes_json() -> Value {
    Value::Array(
        THEMES
            .iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "category": t.category,
                    "display_name": t.display_name,
                    "background": t.background,
                    "palette": &t.palette[..5],
                })
            })
            .collect(),
    )
}

pub fn parse_hex(hex: &str) -> (u8, u8, u8) {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 {
        return (128, 128, 128);
    }
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(128);
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(128);
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(128);
    (r, g, b)
}

pub fn interpolate_gradient(gradient: &[&str; 5], t: f64) -> String {
    let t = t.clamp(0.0, 1.0);
    let scaled = t * 4.0;
    let idx = (scaled.floor() as usize).min(3);
    let frac = scaled - idx as f64;
    let (r1, g1, b1) = parse_hex(gradient[idx]);
    let (r2, g2, b2) = parse_hex(gradient[idx + 1]);
    let r = (r1 as f64 + (r2 as f64 - r1 as f64) * frac).round() as u8;
    let g = (g1 as f64 + (g2 as f64 - g1 as f64) * frac).round() as u8;
    let b = (b1 as f64 + (b2 as f64 - b1 as f64) * frac).round() as u8;
    format!("#{:02X}{:02X}{:02X}", r, g, b)
}

/// Returns high-contrast text color (#1A1A1A or #FFFFFF) for a given hex background.
pub fn contrast_text_color(bg_hex: &str) -> &'static str {
    let (r, g, b) = parse_hex(bg_hex);
    let to_linear = |c: u8| {
        let s = c as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    let lum = 0.2126 * to_linear(r) + 0.7152 * to_linear(g) + 0.0722 * to_linear(b);
    if lum > 0.36 {
        "#1A1A1A"
    } else {
        "#FFFFFF"
    }
}
