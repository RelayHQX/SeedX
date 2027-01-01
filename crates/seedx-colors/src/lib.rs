pub use seedx::theme::Color;

use seedx::gpui::{App, Global, Rgba};
use seedx::prelude::{Plugin, View, ViewContext};

const fn from_hex(value: u32) -> Color {
    Color(Rgba {
        r: ((value >> 16) & 0xff) as f32 / 255.0,
        g: ((value >> 8) & 0xff) as f32 / 255.0,
        b: (value & 0xff) as f32 / 255.0,
        a: 1.0,
    })
}

pub fn hex(value: u32) -> Color {
    Color::hex(value)
}

pub fn hexa(value: u32) -> Color {
    Color::hexa(value)
}

pub fn rgb(red: u8, green: u8, blue: u8) -> Color {
    Color::from(Rgba {
        r: red as f32 / 255.0,
        g: green as f32 / 255.0,
        b: blue as f32 / 255.0,
        a: 1.0,
    })
}

pub fn rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Color {
    Color::from(Rgba {
        r: red as f32 / 255.0,
        g: green as f32 / 255.0,
        b: blue as f32 / 255.0,
        a: alpha as f32 / 255.0,
    })
}

#[derive(Clone, Copy, Debug)]
pub struct ShadePalette {
    pub s50: Color,
    pub s100: Color,
    pub s200: Color,
    pub s300: Color,
    pub s400: Color,
    pub s500: Color,
    pub s600: Color,
    pub s700: Color,
    pub s800: Color,
    pub s900: Color,
    pub s950: Color,
}

impl ShadePalette {
    /// Looks up a shade (`50`, `100`, ..., `950`) from this palette.
    pub const fn get(&self, shade: u16) -> Option<Color> {
        match shade {
            50 => Some(self.s50),
            100 => Some(self.s100),
            200 => Some(self.s200),
            300 => Some(self.s300),
            400 => Some(self.s400),
            500 => Some(self.s500),
            600 => Some(self.s600),
            700 => Some(self.s700),
            800 => Some(self.s800),
            900 => Some(self.s900),
            950 => Some(self.s950),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub slate: ShadePalette,
    pub gray: ShadePalette,
    pub zinc: ShadePalette,
    pub neutral: ShadePalette,
    pub stone: ShadePalette,
    pub red: ShadePalette,
    pub orange: ShadePalette,
    pub amber: ShadePalette,
    pub yellow: ShadePalette,
    pub lime: ShadePalette,
    pub green: ShadePalette,
    pub emerald: ShadePalette,
    pub teal: ShadePalette,
    pub cyan: ShadePalette,
    pub sky: ShadePalette,
    pub blue: ShadePalette,
    pub indigo: ShadePalette,
    pub violet: ShadePalette,
    pub purple: ShadePalette,
    pub fuchsia: ShadePalette,
    pub pink: ShadePalette,
    pub rose: ShadePalette,
}

impl Global for Palette {}

impl Palette {
    /// Manually installs the default [`Palette`] into GPUI globals.
    ///
    /// Prefer registering [`ColorsPlugin`] via `App::new().plugin(ColorsPlugin::new())`.
    pub fn install(cx: &mut App) {
        cx.set_global(Self::default());
    }

    /// Reads the installed [`Palette`] from GPUI globals (falling back to defaults).
    pub fn current(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }

    /// Looks up a color by palette name (e.g. `"blue"`) and shade (`50`..=`950`).
    pub fn get(&self, name: &str, shade: u16) -> Option<Color> {
        let family = match name.to_ascii_lowercase().as_str() {
            "slate" => self.slate,
            "gray" => self.gray,
            "zinc" => self.zinc,
            "neutral" => self.neutral,
            "stone" => self.stone,
            "red" => self.red,
            "orange" => self.orange,
            "amber" => self.amber,
            "yellow" => self.yellow,
            "lime" => self.lime,
            "green" => self.green,
            "emerald" => self.emerald,
            "teal" => self.teal,
            "cyan" => self.cyan,
            "sky" => self.sky,
            "blue" => self.blue,
            "indigo" => self.indigo,
            "violet" => self.violet,
            "purple" => self.purple,
            "fuchsia" => self.fuchsia,
            "pink" => self.pink,
            "rose" => self.rose,
            _ => return None,
        };
        family.get(shade)
    }
}

/// Seedx plugin that installs [`Palette`] as a GPUI `Global` during startup setup.
///
/// `seedx-colors` is not built into `seedx` core; add it to your `Cargo.toml`
/// and register it with `App::new().plugin(ColorsPlugin::new())`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ColorsPlugin {
    palette: Palette,
}

impl ColorsPlugin {
    pub fn new() -> Self {
        Self::default()
    }

    /// Uses a custom [`Palette`] instead of the default Tailwind-inspired colors.
    pub fn with_palette(mut self, palette: Palette) -> Self {
        self.palette = palette;
        self
    }

    /// Customizes the [`Palette`] in place before GPUI setup runs.
    pub fn customize(mut self, f: impl FnOnce(&mut Palette)) -> Self {
        f(&mut self.palette);
        self
    }
}

impl Plugin for ColorsPlugin {
    fn name(&self) -> &'static str {
        "seedx-colors"
    }

    fn setup(&mut self, cx: &mut App) {
        cx.set_global(self.palette);
    }
}

/// Ergonomic `.palette()` helper for GPUI `App` and Seedx `ViewContext`.
pub trait ColorsExt {
    fn palette(&self) -> Palette;
}

impl ColorsExt for App {
    fn palette(&self) -> Palette {
        Palette::current(self)
    }
}

impl<V: View> ColorsExt for ViewContext<'_, '_, '_, V> {
    fn palette(&self) -> Palette {
        self.try_global::<Palette>().copied().unwrap_or_default()
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            slate: palette::slate::shade(),
            gray: palette::gray::shade(),
            zinc: palette::zinc::shade(),
            neutral: palette::neutral::shade(),
            stone: palette::stone::shade(),
            red: palette::red::shade(),
            orange: palette::orange::shade(),
            amber: palette::amber::shade(),
            yellow: palette::yellow::shade(),
            lime: palette::lime::shade(),
            green: palette::green::shade(),
            emerald: palette::emerald::shade(),
            teal: palette::teal::shade(),
            cyan: palette::cyan::shade(),
            sky: palette::sky::shade(),
            blue: palette::blue::shade(),
            indigo: palette::indigo::shade(),
            violet: palette::violet::shade(),
            purple: palette::purple::shade(),
            fuchsia: palette::fuchsia::shade(),
            pink: palette::pink::shade(),
            rose: palette::rose::shade(),
        }
    }
}

macro_rules! palette {
    ($module:ident, $s50:expr, $s100:expr, $s200:expr, $s300:expr, $s400:expr,
     $s500:expr, $s600:expr, $s700:expr, $s800:expr, $s900:expr, $s950:expr) => {
        pub mod $module {
            use super::super::{Color, from_hex};

            pub const S50: Color = from_hex($s50);
            pub const S100: Color = from_hex($s100);
            pub const S200: Color = from_hex($s200);
            pub const S300: Color = from_hex($s300);
            pub const S400: Color = from_hex($s400);
            pub const S500: Color = from_hex($s500);
            pub const S600: Color = from_hex($s600);
            pub const S700: Color = from_hex($s700);
            pub const S800: Color = from_hex($s800);
            pub const S900: Color = from_hex($s900);
            pub const S950: Color = from_hex($s950);

            pub const fn shade() -> crate::ShadePalette {
                crate::ShadePalette {
                    s50: S50,
                    s100: S100,
                    s200: S200,
                    s300: S300,
                    s400: S400,
                    s500: S500,
                    s600: S600,
                    s700: S700,
                    s800: S800,
                    s900: S900,
                    s950: S950,
                }
            }
        }
    };
}

macro_rules! shade_fn {
    ($fn_name:ident, $module:ident) => {
        pub fn $fn_name(shade: u16) -> Option<Color> {
            match shade {
                50 => Some($module::S50),
                100 => Some($module::S100),
                200 => Some($module::S200),
                300 => Some($module::S300),
                400 => Some($module::S400),
                500 => Some($module::S500),
                600 => Some($module::S600),
                700 => Some($module::S700),
                800 => Some($module::S800),
                900 => Some($module::S900),
                950 => Some($module::S950),
                _ => None,
            }
        }
    };
}

pub mod palette {
    use super::Color;

    palette!(slate, 0xf8fafc, 0xf1f5f9, 0xe2e8f0, 0xcbd5e1, 0x94a3b8,
        0x64748b, 0x475569, 0x334155, 0x1e293b, 0x0f172a, 0x020617);
    palette!(gray, 0xf9fafb, 0xf3f4f6, 0xe5e7eb, 0xd1d5db, 0x9ca3af,
        0x6b7280, 0x4b5563, 0x374151, 0x1f2937, 0x111827, 0x030712);
    palette!(zinc, 0xfafafa, 0xf4f4f5, 0xe4e4e7, 0xd4d4d8, 0xa1a1aa,
        0x71717a, 0x52525b, 0x3f3f46, 0x27272a, 0x18181b, 0x09090b);
    palette!(neutral, 0xfafafa, 0xf5f5f5, 0xe5e5e5, 0xd4d4d4, 0xa3a3a3,
        0x737373, 0x525252, 0x404040, 0x262626, 0x171717, 0x0a0a0a);
    palette!(stone, 0xfafaf9, 0xf5f5f4, 0xe7e5e4, 0xd6d3d1, 0xa8a29e,
        0x78716c, 0x57534e, 0x44403c, 0x292524, 0x1c1917, 0x0c0a09);
    palette!(red, 0xfef2f2, 0xffe2e2, 0xffc9c9, 0xffa2a2, 0xff6467,
        0xfb2c36, 0xe7000b, 0xc10007, 0x9f0712, 0x82181a, 0x460619);
    palette!(orange, 0xfff7ed, 0xffedd4, 0xfed7aa, 0xffb86a, 0xff8904,
        0xff6900, 0xf54900, 0xca3500, 0x9f2d00, 0x7e2a0c, 0x441306);
    palette!(amber, 0xfffbeb, 0xfef3c6, 0xfee685, 0xffd230, 0xffb900,
        0xfe9a00, 0xe17100, 0xbb4d00, 0x973c00, 0x7b3306, 0x461901);
    palette!(yellow, 0xfefce8, 0xfef9c2, 0xfff085, 0xffdf20, 0xffd230,
        0xf0b100, 0xd08700, 0xa65f00, 0x894b00, 0x733e0a, 0x432004);
    palette!(lime, 0xf7fee7, 0xecfccb, 0xd8f999, 0xb2f84a, 0x9ae600,
        0x7ccf00, 0x5ea500, 0x497d00, 0x3c6300, 0x35530e, 0x1a2e05);
    palette!(green, 0xf0fdf4, 0xdcfce7, 0xb9f8cf, 0x7bf1a8, 0x05df72,
        0x00c951, 0x00a63e, 0x008236, 0x016630, 0x0d542b, 0x032e15);
    palette!(emerald, 0xecfdf5, 0xd0fae5, 0xa4f4cf, 0x5ee9b5, 0x00d492,
        0x00bc7d, 0x009966, 0x007a55, 0x006045, 0x004f3b, 0x002c22);
    palette!(teal, 0xf0fdfa, 0xcbfbf1, 0x96f7e4, 0x46ecd5, 0x00d5be,
        0x00bba7, 0x009689, 0x00786f, 0x005f5a, 0x004f49, 0x002f2b);
    palette!(cyan, 0xecfeff, 0xcefafe, 0xa2f4fd, 0x53eafd, 0x00d3f2,
        0x00b8db, 0x0092b8, 0x007595, 0x005f78, 0x104e64, 0x083344);
    palette!(sky, 0xf0f9ff, 0xe0f2fe, 0xbae6fd, 0x7dd3fc, 0x38bdf8,
        0x0ea5e9, 0x0284c7, 0x0369a1, 0x075985, 0x0c4a6e, 0x082f49);
    palette!(blue, 0xeff6ff, 0xdbeafe, 0xbddcff, 0x8ec5ff, 0x51a2ff,
        0x2b7fff, 0x155dfc, 0x1447e6, 0x193cb8, 0x1c398e, 0x162456);
    palette!(indigo, 0xeeefff, 0xe0e7ff, 0xc6d2ff, 0xa3b3ff, 0x7c86ff,
        0x615fff, 0x4f39f6, 0x432dd7, 0x372aac, 0x312c85, 0x1e1a4d);
    palette!(violet, 0xf5f3ff, 0xede9fe, 0xddd6ff, 0xc4b4ff, 0xa684ff,
        0x8e51ff, 0x7f22fe, 0x7000e2, 0x5900b8, 0x4d0099, 0x2d0c5b);
    palette!(purple, 0xfaf5ff, 0xf3e8ff, 0xe9d4ff, 0xd8b4fe, 0xc27aff,
        0xad46ff, 0x9810fa, 0x8200db, 0x6e11b0, 0x59168b, 0x3c0366);
    palette!(fuchsia, 0xfdf4ff, 0xfae8ff, 0xf6d2ff, 0xf4b4ff, 0xe879f9,
        0xd946ef, 0xc800de, 0xa800b7, 0x8a0194, 0x721378, 0x4a044e);
    palette!(pink, 0xfdf2f8, 0xfce7f3, 0xfccee8, 0xfda5d5, 0xfa6fff,
        0xf6339a, 0xe60076, 0xc6005c, 0xa3004c, 0x8b004b, 0x510424);
    palette!(rose, 0xfff1f2, 0xffe4e6, 0xffccd3, 0xffa1ad, 0xff637e,
        0xff2056, 0xec003f, 0xc70036, 0xa50036, 0x8b0836, 0x4d0218);

    shade_fn!(slate, slate);
    shade_fn!(gray, gray);
    shade_fn!(zinc, zinc);
    shade_fn!(neutral, neutral);
    shade_fn!(stone, stone);
    shade_fn!(red, red);
    shade_fn!(orange, orange);
    shade_fn!(amber, amber);
    shade_fn!(yellow, yellow);
    shade_fn!(lime, lime);
    shade_fn!(green, green);
    shade_fn!(emerald, emerald);
    shade_fn!(teal, teal);
    shade_fn!(cyan, cyan);
    shade_fn!(sky, sky);
    shade_fn!(blue, blue);
    shade_fn!(indigo, indigo);
    shade_fn!(violet, violet);
    shade_fn!(purple, purple);
    shade_fn!(fuchsia, fuchsia);
    shade_fn!(pink, pink);
    shade_fn!(rose, rose);

    pub fn get(name: &str, shade: u16) -> Option<Color> {
        match name.to_ascii_lowercase().as_str() {
            "slate" => slate(shade),
            "gray" => gray(shade),
            "zinc" => zinc(shade),
            "neutral" => neutral(shade),
            "stone" => stone(shade),
            "red" => red(shade),
            "orange" => orange(shade),
            "amber" => amber(shade),
            "yellow" => yellow(shade),
            "lime" => lime(shade),
            "green" => green(shade),
            "emerald" => emerald(shade),
            "teal" => teal(shade),
            "cyan" => cyan(shade),
            "sky" => sky(shade),
            "blue" => blue(shade),
            "indigo" => indigo(shade),
            "violet" => violet(shade),
            "purple" => purple(shade),
            "fuchsia" => fuchsia(shade),
            "pink" => pink(shade),
            "rose" => rose(shade),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_lookup_and_customization_work() {
        let p = Palette::default();
        assert_eq!(p.get("blue", 500), Some(palette::blue::S500));
        assert_eq!(p.get("BLUE", 500), Some(palette::blue::S500));
        assert_eq!(p.get("unknown", 500), None);
        assert_eq!(p.blue.get(999), None);

        let custom = hex(0x123456);
        let plugin = ColorsPlugin::new().customize(|pal| {
            pal.blue.s500 = custom;
        });
        assert_eq!(plugin.name(), "seedx-colors");
        assert_eq!(plugin.palette.get("blue", 500), Some(custom));
    }

    #[test]
    fn color_constructors_match_expected_channels() {
        assert_eq!(rgb(255, 0, 128).to_gpui().r, 1.0);
        assert_eq!(rgba(0, 0, 0, 0).to_gpui().a, 0.0);
        assert_eq!(hex(0xffffff), Color::WHITE);
    }
}
