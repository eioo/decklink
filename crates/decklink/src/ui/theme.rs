use rune::TextStyle;
use rune::color::hex;

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub window: rune::Color,
    pub surface: rune::Color,
    pub raised: rune::Color,
    pub sunken: rune::Color,
    pub line: rune::Color,
    pub line_subtle: rune::Color,
    pub line_hover: rune::Color,
    pub fg: rune::Color,
    pub fg_muted: rune::Color,
    pub fg_faint: rune::Color,
    pub accent: rune::Color,
    pub accent_hover: rune::Color,
    pub accent_pressed: rune::Color,
    pub accent_ink: rune::Color,
    pub success: rune::Color,
    pub warning: rune::Color,
    pub danger: rune::Color,
    pub focus: rune::Color,
    pub cover: [rune::Color; 6],
}

impl Theme {
    pub fn dark() -> Self {
        let c = |value: &str| hex(value).expect("valid theme colour");
        Self {
            window: c("#0d1117"),
            surface: c("#151b24"),
            raised: c("#1e2633"),
            sunken: c("#0a0e14"),
            line: c("#2b3442"),
            line_subtle: c("#202834"),
            line_hover: c("#3c4a5c"),
            fg: c("#f3f6fc"),
            fg_muted: c("#a6b1c2"),
            fg_faint: c("#8290a3"),
            accent: c("#0ba5f5"),
            accent_hover: c("#38b7ff"),
            accent_pressed: c("#0786c9"),
            accent_ink: c("#06131c"),
            success: c("#58c995"),
            warning: c("#f2bd66"),
            danger: c("#f27d82"),
            focus: c("#72caff"),
            cover: [
                c("#1b2a3d"),
                c("#1d2f35"),
                c("#242b3b"),
                c("#292e41"),
                c("#20303a"),
                c("#293039"),
            ],
        }
    }
}

pub mod type_ {
    use rune::TextStyle;

    pub const WORDMARK: TextStyle = TextStyle::new(20.0, 600.0);
    pub const PAGE: TextStyle = TextStyle::new(27.0, 600.0);
    pub const DIALOG: TextStyle = TextStyle::new(22.0, 600.0);
    pub const SECTION: TextStyle = TextStyle::new(16.0, 600.0);
    pub const SECTION_LABEL: TextStyle = TextStyle::new(12.0, 600.0);
    pub const INSPECTOR_TITLE: TextStyle = TextStyle::new(22.0, 600.0);
    pub const TITLE: TextStyle = TextStyle::new(18.0, 600.0);
    pub const CARD: TextStyle = TextStyle::new(14.0, 600.0);
    pub const BODY: TextStyle = TextStyle::new(13.0, 400.0);
    pub const COMPACT: TextStyle = TextStyle::new(13.0, 500.0);
    pub const METADATA: TextStyle = TextStyle::new(11.0, 400.0);
    pub const LABEL: TextStyle = TextStyle::new(11.0, 500.0);
    pub const MONO: TextStyle = TextStyle::new(11.0, 400.0).mono();
}

pub const CONTROL: f32 = 40.0;
pub const COMPACT_CONTROL: f32 = 36.0;
pub const HEADER: f32 = 56.0;
pub const HEADER_WIDE: f32 = 64.0;
pub const RAIL: f32 = 56.0;
pub const STATUS_RAIL: f32 = 44.0;
pub const RADIUS: f32 = 6.0;
pub const RADIUS_CARD: f32 = 8.0;
pub const RADIUS_WINDOW: f32 = 12.0;

pub fn _unused(_: TextStyle) {}
