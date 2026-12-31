use crate::i18n::Strings;
use iced::widget::{button, container, scrollable, slider, text_input, toggler};
use iced::{Background, Border, Color, Shadow, Theme, Vector};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeId {
    #[default]
    Lav,
    Kagit,
    Keten,
    Buz,
    Komur,
    Orman,
    Kar,
}

impl ThemeId {
    pub const ALL: [ThemeId; 7] = [
        ThemeId::Lav,
        ThemeId::Kagit,
        ThemeId::Keten,
        ThemeId::Buz,
        ThemeId::Komur,
        ThemeId::Orman,
        ThemeId::Kar,
    ];

    pub fn label(self, s: Strings) -> &'static str {
        match self {
            ThemeId::Lav => s.theme_lav,
            ThemeId::Kagit => s.theme_kagit,
            ThemeId::Keten => s.theme_keten,
            ThemeId::Buz => s.theme_buz,
            ThemeId::Komur => s.theme_komur,
            ThemeId::Orman => s.theme_orman,
            ThemeId::Kar => s.theme_kar,
        }
    }

    pub fn accent_rgb(self) -> [u8; 3] {
        match self {
            ThemeId::Lav => [224, 62, 54],
            ThemeId::Kagit => [196, 77, 41],
            ThemeId::Keten => [63, 106, 82],
            ThemeId::Buz => [43, 92, 230],
            ThemeId::Komur => [227, 114, 80],
            ThemeId::Orman => [95, 168, 133],
            ThemeId::Kar => [124, 196, 250],
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            ThemeId::Lav => Palette {
                bg: hex(0x232428),
                surface: hex(0x2D2F35),
                soft: hex(0x383B42),
                soft_hover: hex(0x444852),
                text: hex(0xF5F5F4),
                muted: hex(0xA8ABB4),
                accent: hex(0xE03E36),
                accent_hover: hex(0xEC4E46),
                accent_soft: rgba(0xE03E36, 0.16),
                ink: hex(0xF5F5F4),
                ink_hover: hex(0xE2E2E0),
                ink_text: hex(0x1E1F23),
                shadow: rgba(0x000000, 0.30),
                is_dark: true,
            },
            ThemeId::Kagit => Palette {
                bg: hex(0xF6F4EF),
                surface: hex(0xFFFFFF),
                soft: hex(0xECE8DF),
                soft_hover: hex(0xE1DCD1),
                text: hex(0x181715),
                muted: hex(0x66625B),
                accent: hex(0xC44D29),
                accent_hover: hex(0xAE4120),
                accent_soft: rgba(0xC44D29, 0.12),
                ink: hex(0x181715),
                ink_hover: hex(0x2D2B27),
                ink_text: hex(0xFAF8F4),
                shadow: rgba(0x181715, 0.07),
                is_dark: false,
            },
            ThemeId::Keten => Palette {
                bg: hex(0xF1EFE8),
                surface: hex(0xFAF9F5),
                soft: hex(0xE5E0D5),
                soft_hover: hex(0xD8D2C4),
                text: hex(0x1E1B18),
                muted: hex(0x6B645C),
                accent: hex(0x3F6A52),
                accent_hover: hex(0x335743),
                accent_soft: rgba(0x3F6A52, 0.12),
                ink: hex(0x1E1B18),
                ink_hover: hex(0x342F2A),
                ink_text: hex(0xFAF9F5),
                shadow: rgba(0x1E1B18, 0.07),
                is_dark: false,
            },
            ThemeId::Buz => Palette {
                bg: hex(0xF3F5F8),
                surface: hex(0xFFFFFF),
                soft: hex(0xE6EBF1),
                soft_hover: hex(0xD9E1EA),
                text: hex(0x14181F),
                muted: hex(0x5B6573),
                accent: hex(0x2B5CE6),
                accent_hover: hex(0x214BC4),
                accent_soft: rgba(0x2B5CE6, 0.10),
                ink: hex(0x14181F),
                ink_hover: hex(0x262E3B),
                ink_text: hex(0xFFFFFF),
                shadow: rgba(0x14181F, 0.07),
                is_dark: false,
            },
            ThemeId::Komur => Palette {
                bg: hex(0x1C1D22),
                surface: hex(0x25272E),
                soft: hex(0x2F313A),
                soft_hover: hex(0x393C47),
                text: hex(0xF2F2F0),
                muted: hex(0x9FA1AB),
                accent: hex(0xE37250),
                accent_hover: hex(0xEB8465),
                accent_soft: rgba(0xE37250, 0.16),
                ink: hex(0xF2F2F0),
                ink_hover: hex(0xE0E0DC),
                ink_text: hex(0x1C1D22),
                shadow: rgba(0x000000, 0.30),
                is_dark: true,
            },
            ThemeId::Orman => Palette {
                bg: hex(0x171F1C),
                surface: hex(0x202A26),
                soft: hex(0x293631),
                soft_hover: hex(0x33433D),
                text: hex(0xEEF2EE),
                muted: hex(0x97A69E),
                accent: hex(0x5FA885),
                accent_hover: hex(0x73B796),
                accent_soft: rgba(0x5FA885, 0.16),
                ink: hex(0xEEF2EE),
                ink_hover: hex(0xDCE4DC),
                ink_text: hex(0x171F1C),
                shadow: rgba(0x000000, 0.30),
                is_dark: true,
            },
            ThemeId::Kar => Palette {
                bg: hex(0x141B26),
                surface: hex(0x1C2534),
                soft: hex(0x253246),
                soft_hover: hex(0x2F3F57),
                text: hex(0xF2F6FA),
                muted: hex(0x96A8BE),
                accent: hex(0x7CC4FA),
                accent_hover: hex(0x94D1FC),
                accent_soft: rgba(0x7CC4FA, 0.16),
                ink: hex(0xF2F6FA),
                ink_hover: hex(0xDCE6F2),
                ink_text: hex(0x141B26),
                shadow: rgba(0x000000, 0.34),
                is_dark: true,
            },
        }
    }

    pub fn to_iced_theme(self) -> Theme {
        let p = self.palette();
        Theme::custom(
            format!("{self:?}"),
            iced::theme::Palette {
                background: p.bg,
                text: p.text,
                primary: p.accent,
                success: p.accent,
                danger: hex(0xC94038),
            },
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub surface: Color,
    pub soft: Color,
    pub soft_hover: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_soft: Color,
    pub ink: Color,
    pub ink_hover: Color,
    pub ink_text: Color,
    pub shadow: Color,
    pub is_dark: bool,
}

const fn hex(rgb: u32) -> Color {
    Color::from_rgb(
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
    )
}

const fn rgba(rgb: u32, a: f32) -> Color {
    Color::from_rgba(
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
        a,
    )
}

pub const SUBJECT_COUNT: usize = 8;

const SUBJECT_LIGHT: [u32; SUBJECT_COUNT] = [
    0xC45638, // Terracotta
    0x2E6BB0, // Cobalt
    0x337A5C, // Emerald
    0xC48423, // Amber
    0x7B56A8, // Plum
    0x23828A, // Teal
    0xB84A6E, // Rose
    0x646D7A, // Slate
];

const SUBJECT_DARK: [u32; SUBJECT_COUNT] = [
    0xE37B5C, // Terracotta
    0x619BE0, // Cobalt
    0x59B38C, // Emerald
    0xE3AB4D, // Amber
    0xA882D6, // Plum
    0x4EB3BC, // Teal
    0xDE7497, // Rose
    0x98A2B0, // Slate
];

pub fn subject_color(idx: u8, is_dark: bool) -> Color {
    let i = (idx as usize) % SUBJECT_COUNT;
    if is_dark {
        hex(SUBJECT_DARK[i])
    } else {
        hex(SUBJECT_LIGHT[i])
    }
}

pub fn page_container(p: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(p.bg)),
        text_color: Some(p.text),
        ..Default::default()
    }
}

pub fn surface_card(p: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(p.surface)),
        text_color: Some(p.text),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 20.0.into(),
        },
        shadow: Shadow {
            color: p.shadow,
            offset: Vector::new(0.0, 12.0),
            blur_radius: 32.0,
        },
    }
}

pub fn side_panel(p: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(p.surface)),
        text_color: Some(p.text),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 18.0.into(),
        },
        shadow: Shadow {
            color: p.shadow,
            offset: Vector::new(0.0, 6.0),
            blur_radius: 22.0,
        },
    }
}

pub fn kpi_card(p: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(p.bg)),
        text_color: Some(p.text),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 12.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn row_card(p: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(p.bg)),
        text_color: Some(p.text),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 12.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn tinted_row_card(p: Palette, color: Color) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color { a: 0.14, ..color })),
        text_color: Some(p.text),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 12.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn active_row_card(p: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(p.accent_soft)),
        text_color: Some(p.text),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 12.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn pill_badge(p: Palette, accent: bool) -> container::Style {
    container::Style {
        background: Some(Background::Color(if accent {
            p.accent_soft
        } else {
            p.soft
        })),
        text_color: Some(if accent { p.accent } else { p.muted }),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 10.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn segmented_bar(p: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(p.soft)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 13.0.into(),
        },
        shadow: Shadow::default(),
        text_color: Some(p.text),
    }
}

pub fn segment_button(
    p: Palette,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        if active {
            button::Style {
                background: Some(Background::Color(p.surface)),
                text_color: p.text,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 10.0.into(),
                },
                shadow: Shadow {
                    color: p.shadow,
                    offset: Vector::new(0.0, 2.0),
                    blur_radius: 8.0,
                },
            }
        } else {
            let (bg, fg) = match status {
                button::Status::Hovered => (Some(Background::Color(p.soft_hover)), p.text),
                button::Status::Pressed => (Some(Background::Color(p.surface)), p.text),
                _ => (None, p.muted),
            };
            button::Style {
                background: bg,
                text_color: fg,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 10.0.into(),
                },
                shadow: Shadow::default(),
            }
        }
    }
}

pub fn nav_button(p: Palette, active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, fg) = if active {
            match status {
                button::Status::Hovered => (Some(Background::Color(p.soft_hover)), p.text),
                _ => (Some(Background::Color(p.soft)), p.text),
            }
        } else {
            match status {
                button::Status::Hovered => (Some(Background::Color(p.soft)), p.text),
                button::Status::Pressed => (Some(Background::Color(p.soft_hover)), p.text),
                _ => (None, p.muted),
            }
        };
        button::Style {
            background: bg,
            text_color: fg,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 9.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn window_ctrl_button(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, fg) = match status {
            button::Status::Hovered => (Some(Background::Color(p.soft)), p.text),
            button::Status::Pressed => (Some(Background::Color(p.soft_hover)), p.text),
            _ => (None, p.muted),
        };
        button::Style {
            background: bg,
            text_color: fg,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn window_close_button(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    let close_red = hex(0xD1433A);
    move |_theme, status| {
        let (bg, fg) = match status {
            button::Status::Hovered => (Some(Background::Color(close_red)), hex(0xFFFFFF)),
            button::Status::Pressed => (Some(Background::Color(hex(0xB8362E))), hex(0xFFFFFF)),
            _ => (None, p.muted),
        };
        button::Style {
            background: bg,
            text_color: fg,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn primary_button(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, fg) = match status {
            button::Status::Hovered => (p.accent_hover, hex(0xFFFFFF)),
            button::Status::Pressed => (p.ink_hover, p.ink_text),
            _ => (p.ink, p.ink_text),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 12.0.into(),
            },
            shadow: Shadow {
                color: p.shadow,
                offset: Vector::new(0.0, 4.0),
                blur_radius: 14.0,
            },
        }
    }
}

pub fn accent_button(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = match status {
            button::Status::Hovered => p.accent_hover,
            button::Status::Pressed => p.accent,
            _ => p.accent,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: hex(0xFFFFFF),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 12.0.into(),
            },
            shadow: Shadow {
                color: p.shadow,
                offset: Vector::new(0.0, 4.0),
                blur_radius: 14.0,
            },
        }
    }
}

pub fn secondary_button(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = match status {
            button::Status::Hovered => p.soft_hover,
            button::Status::Pressed => p.surface,
            _ => p.soft,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.text,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 12.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn danger_solid_button(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    let base = hex(0xC94038);
    let hover = hex(0xB3342D);
    move |_theme, status| {
        let bg = match status {
            button::Status::Hovered => hover,
            button::Status::Pressed => base,
            _ => base,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: hex(0xFFFFFF),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 12.0.into(),
            },
            shadow: Shadow {
                color: p.shadow,
                offset: Vector::new(0.0, 4.0),
                blur_radius: 12.0,
            },
        }
    }
}

pub fn ghost_button(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, fg) = match status {
            button::Status::Hovered => (Some(Background::Color(p.soft)), p.text),
            button::Status::Pressed => (Some(Background::Color(p.soft_hover)), p.text),
            _ => (None, p.muted),
        };
        button::Style {
            background: bg,
            text_color: fg,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 9.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn danger_button(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    let red = if p.is_dark {
        hex(0xE06C65)
    } else {
        hex(0xB83A32)
    };
    move |_theme, status| {
        let (bg, fg) = match status {
            button::Status::Hovered => (Some(Background::Color(rgba(0xC94038, 0.14))), red),
            button::Status::Pressed => (Some(Background::Color(rgba(0xC94038, 0.22))), red),
            _ => (None, p.muted),
        };
        button::Style {
            background: bg,
            text_color: fg,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 9.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn stepper_button(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, fg) = match status {
            button::Status::Hovered => (p.soft_hover, p.text),
            button::Status::Pressed => (p.accent, hex(0xFFFFFF)),
            _ => (p.soft, p.text),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 9.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn task_check_button(
    p: Palette,
    color: Color,
    done: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        if done {
            button::Style {
                background: Some(Background::Color(color)),
                text_color: hex(0xFFFFFF),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 7.0.into(),
                },
                shadow: Shadow::default(),
            }
        } else {
            let bg = match status {
                button::Status::Hovered => Color { a: 0.16, ..color },
                _ => p.surface,
            };
            let b_color = match status {
                button::Status::Hovered => color,
                _ => Color { a: 0.55, ..color },
            };
            button::Style {
                background: Some(Background::Color(bg)),
                text_color: color,
                border: Border {
                    color: b_color,
                    width: 1.5,
                    radius: 7.0.into(),
                },
                shadow: Shadow::default(),
            }
        }
    }
}

pub fn task_select_button(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, _status| button::Style {
        background: None,
        text_color: p.text,
        border: Border::default(),
        shadow: Shadow::default(),
    }
}

pub fn subject_dot_button(
    p: Palette,
    color: Color,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (border_c, border_w) = if active {
            (p.text, 2.0)
        } else {
            match status {
                button::Status::Hovered => (Color { a: 0.6, ..p.text }, 1.5),
                _ => (Color::TRANSPARENT, 0.0),
            }
        };
        button::Style {
            background: Some(Background::Color(color)),
            text_color: color,
            border: Border {
                color: border_c,
                width: border_w,
                radius: 999.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn clean_input(p: Palette) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_theme, status| {
        let (bg, border_color, border_w) = match status {
            text_input::Status::Focused => (p.surface, p.accent, 1.5),
            text_input::Status::Hovered => (p.soft, Color::TRANSPARENT, 0.0),
            _ => (p.bg, Color::TRANSPARENT, 0.0),
        };
        text_input::Style {
            background: Background::Color(bg),
            border: Border {
                color: border_color,
                width: border_w,
                radius: 11.0.into(),
            },
            icon: p.muted,
            placeholder: p.muted,
            value: p.text,
            selection: p.accent_soft,
        }
    }
}

pub fn modern_toggler(p: Palette) -> impl Fn(&Theme, toggler::Status) -> toggler::Style {
    move |_theme, status| {
        let (bg, fg) = match status {
            toggler::Status::Active { is_toggled } => {
                if is_toggled {
                    (p.accent, hex(0xFFFFFF))
                } else {
                    (p.soft_hover, p.surface)
                }
            }
            toggler::Status::Hovered { is_toggled } => {
                if is_toggled {
                    (p.accent_hover, hex(0xFFFFFF))
                } else {
                    (p.muted, p.surface)
                }
            }
            toggler::Status::Disabled => (p.soft, p.muted),
        };

        toggler::Style {
            background: bg,
            background_border_width: 0.0,
            background_border_color: Color::TRANSPARENT,
            foreground: fg,
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
        }
    }
}

pub fn modern_slider(p: Palette) -> impl Fn(&Theme, slider::Status) -> slider::Style {
    move |_theme, status| {
        let (handle_bg, handle_r, active_fill) = match status {
            slider::Status::Hovered => (p.accent, 7.5, p.accent),
            slider::Status::Dragged => (p.accent_hover, 8.0, p.accent_hover),
            slider::Status::Active => (p.text, 6.5, p.accent),
        };
        slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(active_fill),
                    Background::Color(p.soft_hover),
                ),
                width: 5.0,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 999.0.into(),
                },
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle { radius: handle_r },
                background: Background::Color(handle_bg),
                border_width: 2.0,
                border_color: p.surface,
            },
        }
    }
}

pub fn theme_chip_button(
    p: Palette,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = if active {
            p.accent_soft
        } else {
            match status {
                button::Status::Hovered => p.soft,
                button::Status::Pressed => p.soft_hover,
                _ => p.bg,
            }
        };
        let border_color = if active {
            p.accent
        } else {
            Color::TRANSPARENT
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.text,
            border: Border {
                color: border_color,
                width: if active { 1.5 } else { 0.0 },
                radius: 12.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn progress_track_style(p: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(p.soft)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

pub fn progress_fill_style(color: Color) -> container::Style {
    container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

pub fn modal_backdrop() -> container::Style {
    container::Style {
        background: Some(Background::Color(rgba(0x0A0B0E, 0.48))),
        ..Default::default()
    }
}

pub fn toast_card(p: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(p.ink)),
        text_color: Some(p.ink_text),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 12.0.into(),
        },
        shadow: Shadow {
            color: rgba(0x000000, 0.25),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 22.0,
        },
    }
}

pub fn clean_scrollable(
    p: Palette,
) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
    move |_theme, status| {
        let scroller_color = match status {
            scrollable::Status::Hovered { .. } | scrollable::Status::Dragged { .. } => p.muted,
            scrollable::Status::Active => p.soft_hover,
        };
        let rail = scrollable::Rail {
            background: None,
            border: Border::default(),
            scroller: scrollable::Scroller {
                color: scroller_color,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 999.0.into(),
                },
            },
        };
        scrollable::Style {
            container: container::Style::default(),
            vertical_rail: rail,
            horizontal_rail: rail,
            gap: None,
        }
    }
}
