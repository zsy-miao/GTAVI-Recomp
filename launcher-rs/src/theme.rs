use iced::{
    Border, Color, Theme,
    theme::Palette,
    widget::{button, container, pick_list, scrollable, text_input},
};

pub const BG: Color = Color::from_rgb(0.043, 0.055, 0.090); // #0B0E17
pub const CARD: Color = Color::from_rgb(0.075, 0.094, 0.149); // #131826
pub const CARD_ELEVATED: Color = Color::from_rgb(0.098, 0.125, 0.196); // #192032
pub const BORDER: Color = Color::from_rgb(0.118, 0.149, 0.231); // #1E263B
pub const FG: Color = Color::from_rgb(0.945, 0.957, 0.980); // #F1F4FA
pub const FG_MUTED: Color = Color::from_rgb(0.600, 0.651, 0.761); // #99A6C2
pub const FLAMINGO: Color = Color::from_rgb(1.000, 0.302, 0.616); // #FF4D9D
pub const FLAMINGO_HOVER: Color = Color::from_rgb(1.000, 0.420, 0.682);
pub const CYAN: Color = Color::from_rgb(0.220, 0.910, 1.000); // #38E8FF
pub const OK: Color = Color::from_rgb(0.133, 0.827, 0.627); // #22D3A0
pub const WARN: Color = Color::from_rgb(0.984, 0.749, 0.141); // #FBBF24
pub const DANGER: Color = Color::from_rgb(0.957, 0.247, 0.369); // #F43F5E

pub fn cal_theme() -> Theme {
    Theme::custom(
        "Cal Vice Midnight".to_owned(),
        Palette {
            background: BG,
            text: FG,
            primary: FLAMINGO,
            success: OK,
            danger: DANGER,
        },
    )
}

pub fn top_bar(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgb(0.035, 0.045, 0.075).into()),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

pub fn card(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(CARD.into()),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn card_highlight(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(CARD_ELEVATED.into()),
        border: Border {
            color: Color { a: 0.45, ..FLAMINGO },
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn pill(color: Color) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| container::Style {
        background: Some(Color { a: 0.14, ..color }.into()),
        border: Border {
            color: Color { a: 0.45, ..color },
            width: 1.0,
            radius: 999.0.into(),
        },
        text_color: Some(color),
        ..Default::default()
    }
}

pub fn hero_overlay(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color { a: 0.58, r: 0.035, g: 0.045, b: 0.075 }.into()),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 12.0.into(),
        },
        ..Default::default()
    }
}

pub fn primary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => FLAMINGO_HOVER,
        button::Status::Disabled => Color { a: 0.35, ..FLAMINGO },
        button::Status::Active => FLAMINGO,
    };
    button::Style {
        background: Some(bg.into()),
        text_color: Color::WHITE,
        border: Border {
            color: Color { a: 0.85, ..FLAMINGO_HOVER },
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn secondary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, border) = match status {
        button::Status::Hovered | button::Status::Pressed => (CARD_ELEVATED, FLAMINGO),
        button::Status::Disabled => (CARD, BORDER),
        button::Status::Active => (CARD, BORDER),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: if matches!(status, button::Status::Disabled) { FG_MUTED } else { FG },
        border: Border {
            color: border,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn danger_button(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => Color::from_rgb(1.0, 0.35, 0.45),
        _ => DANGER,
    };
    button::Style {
        background: Some(bg.into()),
        text_color: Color::WHITE,
        border: Border {
            color: DANGER,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn tab_button(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let bg = if active {
            Color { a: 0.16, ..FLAMINGO }
        } else if matches!(status, button::Status::Hovered) {
            CARD_ELEVATED
        } else {
            Color::TRANSPARENT
        };
        button::Style {
            background: Some(bg.into()),
            text_color: if active { FLAMINGO } else { FG_MUTED },
            border: Border {
                color: if active { FLAMINGO } else { Color::TRANSPARENT },
                width: if active { 1.0 } else { 0.0 },
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn input_style(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused => FLAMINGO,
        text_input::Status::Hovered => Color { a: 0.6, ..FLAMINGO },
        _ => BORDER,
    };
    text_input::Style {
        background: BG.into(),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 6.0.into(),
        },
        icon: FG_MUTED,
        placeholder: FG_MUTED,
        value: FG,
        selection: Color { a: 0.35, ..FLAMINGO },
    }
}

pub fn pick_style(_theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let border_color = match status {
        pick_list::Status::Opened | pick_list::Status::Hovered => FLAMINGO,
        pick_list::Status::Active => BORDER,
    };
    pick_list::Style {
        text_color: FG,
        placeholder_color: FG_MUTED,
        handle_color: FLAMINGO,
        background: BG.into(),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 6.0.into(),
        },
    }
}

pub fn log_box(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgb(0.031, 0.039, 0.067).into()),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn scroll_style(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let mut style = scrollable::default(theme, status);
    style.vertical_rail.scroller.color = Color { a: 0.45, ..FLAMINGO };
    style
}
