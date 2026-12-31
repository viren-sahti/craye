use std::path::PathBuf;

use crossterm::style::Color;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::platform;

#[derive(Clone, Debug)]
pub struct Theme {
    pub name: String,
    pub bg: Color,
    pub fg: Color,
    pub current_line_bg: Color,
    pub gutter_bg: Color,
    pub gutter_fg: Color,
    pub gutter_active_fg: Color,
    pub keyword: Color,
    pub type_: Color,
    pub number: Color,
    pub string: Color,
    pub comment: Color,
    pub operator: Color,
    pub function: Color,
    pub constant: Color,
    pub punctuation: Color,
    pub selection_bg: Color,
    pub selection_fg: Color,
    pub block_selection_bg: Color,
    pub block_selection_fg: Color,
    pub bracket_match_bg: Color,
    pub bracket_match_fg: Color,
    pub cursor_fg: Color,
    pub cursor_bg: Color,
    pub status_normal_bg: Color,
    pub status_normal_fg: Color,
    pub status_visual_bg: Color,
    pub status_visual_fg: Color,
    pub status_search_bg: Color,
    pub status_search_fg: Color,
    pub status_command_bg: Color,
    pub status_command_fg: Color,
    pub status_menu_bg: Color,
    pub status_menu_fg: Color,
    pub message_bg: Color,
    pub message_fg: Color,
    pub menu_bg: Color,
    pub menu_fg: Color,
    pub menu_selected_bg: Color,
    pub menu_selected_fg: Color,
    pub menu_border: Color,
    pub search_bg: Color,
    pub search_fg: Color,
    pub search_current_bg: Color,
    pub search_current_fg: Color,
    pub tab_bar_bg: Color,
    pub tab_bar_fg: Color,
    pub tab_active_bg: Color,
    pub tab_active_fg: Color,
    pub tab_modified_fg: Color,
    pub whitespace: Color,
    pub indent_guide: Color,
    pub error: Color,
    pub warning: Color,
    pub info: Color,
    pub hint: Color,
}

#[derive(Default, Debug, Serialize, Deserialize)]
struct RawTheme {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub bg: Option<String>,
    #[serde(default)]
    pub fg: Option<String>,
    #[serde(default)]
    pub current_line_bg: Option<String>,
    #[serde(default)]
    pub gutter_bg: Option<String>,
    #[serde(default)]
    pub gutter_fg: Option<String>,
    #[serde(default)]
    pub gutter_active_fg: Option<String>,
    #[serde(default)]
    pub keyword: Option<String>,
    #[serde(rename = "type", default)]
    pub type_: Option<String>,
    #[serde(default)]
    pub number: Option<String>,
    #[serde(default)]
    pub string: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub operator: Option<String>,
    #[serde(default)]
    pub function: Option<String>,
    #[serde(default)]
    pub constant: Option<String>,
    #[serde(default)]
    pub punctuation: Option<String>,
    #[serde(default)]
    pub selection_bg: Option<String>,
    #[serde(default)]
    pub selection_fg: Option<String>,
    #[serde(default)]
    pub block_selection_bg: Option<String>,
    #[serde(default)]
    pub block_selection_fg: Option<String>,
    #[serde(default)]
    pub bracket_match_bg: Option<String>,
    #[serde(default)]
    pub bracket_match_fg: Option<String>,
    #[serde(default)]
    pub cursor_fg: Option<String>,
    #[serde(default)]
    pub cursor_bg: Option<String>,
    #[serde(default)]
    pub status_normal_bg: Option<String>,
    #[serde(default)]
    pub status_normal_fg: Option<String>,
    #[serde(default)]
    pub status_visual_bg: Option<String>,
    #[serde(default)]
    pub status_visual_fg: Option<String>,
    #[serde(default)]
    pub status_search_bg: Option<String>,
    #[serde(default)]
    pub status_search_fg: Option<String>,
    #[serde(default)]
    pub status_command_bg: Option<String>,
    #[serde(default)]
    pub status_command_fg: Option<String>,
    #[serde(default)]
    pub status_menu_bg: Option<String>,
    #[serde(default)]
    pub status_menu_fg: Option<String>,
    #[serde(default)]
    pub message_bg: Option<String>,
    #[serde(default)]
    pub message_fg: Option<String>,
    #[serde(default)]
    pub menu_bg: Option<String>,
    #[serde(default)]
    pub menu_fg: Option<String>,
    #[serde(default)]
    pub menu_selected_bg: Option<String>,
    #[serde(default)]
    pub menu_selected_fg: Option<String>,
    #[serde(default)]
    pub menu_border: Option<String>,
    #[serde(default)]
    pub search_bg: Option<String>,
    #[serde(default)]
    pub search_fg: Option<String>,
    #[serde(default)]
    pub search_current_bg: Option<String>,
    #[serde(default)]
    pub search_current_fg: Option<String>,
    #[serde(default)]
    pub tab_bar_bg: Option<String>,
    #[serde(default)]
    pub tab_bar_fg: Option<String>,
    #[serde(default)]
    pub tab_active_bg: Option<String>,
    #[serde(default)]
    pub tab_active_fg: Option<String>,
    #[serde(default)]
    pub tab_modified_fg: Option<String>,
    #[serde(default)]
    pub whitespace: Option<String>,
    #[serde(default)]
    pub indent_guide: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub warning: Option<String>,
    #[serde(default)]
    pub info: Option<String>,
    #[serde(default)]
    pub hint: Option<String>,
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase().replace(['_', ' '], "-")
}

pub fn parse_color(input: &str) -> Result<Color> {
    let s = norm(input);
    if s.is_empty() || s == "reset" || s == "default" || s == "none" {
        return Ok(Color::Reset);
    }
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(Error::Message(format!("invalid hex color: {}", input)));
        }
        let r = u8::from_str_radix(&hex[0..2], 16)
            .map_err(|_| Error::Message(format!("invalid hex color: {}", input)))?;
        let g = u8::from_str_radix(&hex[2..4], 16)
            .map_err(|_| Error::Message(format!("invalid hex color: {}", input)))?;
        let b = u8::from_str_radix(&hex[4..6], 16)
            .map_err(|_| Error::Message(format!("invalid hex color: {}", input)))?;
        return Ok(Color::Rgb { r, g, b });
    }
    if let Ok(n) = s.parse::<u8>() {
        return Ok(Color::AnsiValue(n));
    }
    let c = match s.as_str() {
        "black" => Color::Black,
        "dark-red" | "darkred" => Color::DarkRed,
        "dark-green" | "darkgreen" => Color::DarkGreen,
        "dark-yellow" | "darkyellow" => Color::DarkYellow,
        "dark-blue" | "darkblue" => Color::DarkBlue,
        "dark-magenta" | "darkmagenta" => Color::DarkMagenta,
        "dark-cyan" | "darkcyan" => Color::DarkCyan,
        "dark-grey" | "darkgrey" | "dark-gray" | "darkgray" => Color::DarkGrey,
        "red" => Color::Red,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "blue" => Color::Blue,
        "magenta" => Color::Magenta,
        "cyan" => Color::Cyan,
        "grey" | "gray" => Color::Grey,
        "white" => Color::White,
        _ => return Err(Error::Message(format!("unknown color: {}", input))),
    };
    Ok(c)
}

fn color_to_string(c: Color) -> String {
    match c {
        Color::Reset => "reset".to_string(),
        Color::Black => "black".to_string(),
        Color::DarkGrey => "dark-grey".to_string(),
        Color::Red => "red".to_string(),
        Color::DarkRed => "dark-red".to_string(),
        Color::Green => "green".to_string(),
        Color::DarkGreen => "dark-green".to_string(),
        Color::Yellow => "yellow".to_string(),
        Color::DarkYellow => "dark-yellow".to_string(),
        Color::Blue => "blue".to_string(),
        Color::DarkBlue => "dark-blue".to_string(),
        Color::Magenta => "magenta".to_string(),
        Color::DarkMagenta => "dark-magenta".to_string(),
        Color::Cyan => "cyan".to_string(),
        Color::DarkCyan => "dark-cyan".to_string(),
        Color::White => "white".to_string(),
        Color::Grey => "grey".to_string(),
        Color::Rgb { r, g, b } => format!("#{:02x}{:02x}{:02x}", r, g, b),
        Color::AnsiValue(n) => n.to_string(),
    }
}

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb { r, g, b }
}

impl Theme {
    fn to_raw(&self) -> RawTheme {
        RawTheme {
            name: Some(self.name.clone()),
            bg: Some(color_to_string(self.bg)),
            fg: Some(color_to_string(self.fg)),
            current_line_bg: Some(color_to_string(self.current_line_bg)),
            gutter_bg: Some(color_to_string(self.gutter_bg)),
            gutter_fg: Some(color_to_string(self.gutter_fg)),
            gutter_active_fg: Some(color_to_string(self.gutter_active_fg)),
            keyword: Some(color_to_string(self.keyword)),
            type_: Some(color_to_string(self.type_)),
            number: Some(color_to_string(self.number)),
            string: Some(color_to_string(self.string)),
            comment: Some(color_to_string(self.comment)),
            operator: Some(color_to_string(self.operator)),
            function: Some(color_to_string(self.function)),
            constant: Some(color_to_string(self.constant)),
            punctuation: Some(color_to_string(self.punctuation)),
            selection_bg: Some(color_to_string(self.selection_bg)),
            selection_fg: Some(color_to_string(self.selection_fg)),
            block_selection_bg: Some(color_to_string(self.block_selection_bg)),
            block_selection_fg: Some(color_to_string(self.block_selection_fg)),
            bracket_match_bg: Some(color_to_string(self.bracket_match_bg)),
            bracket_match_fg: Some(color_to_string(self.bracket_match_fg)),
            cursor_fg: Some(color_to_string(self.cursor_fg)),
            cursor_bg: Some(color_to_string(self.cursor_bg)),
            status_normal_bg: Some(color_to_string(self.status_normal_bg)),
            status_normal_fg: Some(color_to_string(self.status_normal_fg)),
            status_visual_bg: Some(color_to_string(self.status_visual_bg)),
            status_visual_fg: Some(color_to_string(self.status_visual_fg)),
            status_search_bg: Some(color_to_string(self.status_search_bg)),
            status_search_fg: Some(color_to_string(self.status_search_fg)),
            status_command_bg: Some(color_to_string(self.status_command_bg)),
            status_command_fg: Some(color_to_string(self.status_command_fg)),
            status_menu_bg: Some(color_to_string(self.status_menu_bg)),
            status_menu_fg: Some(color_to_string(self.status_menu_fg)),
            message_bg: Some(color_to_string(self.message_bg)),
            message_fg: Some(color_to_string(self.message_fg)),
            menu_bg: Some(color_to_string(self.menu_bg)),
            menu_fg: Some(color_to_string(self.menu_fg)),
            menu_selected_bg: Some(color_to_string(self.menu_selected_bg)),
            menu_selected_fg: Some(color_to_string(self.menu_selected_fg)),
            menu_border: Some(color_to_string(self.menu_border)),
            search_bg: Some(color_to_string(self.search_bg)),
            search_fg: Some(color_to_string(self.search_fg)),
            search_current_bg: Some(color_to_string(self.search_current_bg)),
            search_current_fg: Some(color_to_string(self.search_current_fg)),
            tab_bar_bg: Some(color_to_string(self.tab_bar_bg)),
            tab_bar_fg: Some(color_to_string(self.tab_bar_fg)),
            tab_active_bg: Some(color_to_string(self.tab_active_bg)),
            tab_active_fg: Some(color_to_string(self.tab_active_fg)),
            tab_modified_fg: Some(color_to_string(self.tab_modified_fg)),
            whitespace: Some(color_to_string(self.whitespace)),
            indent_guide: Some(color_to_string(self.indent_guide)),
            error: Some(color_to_string(self.error)),
            warning: Some(color_to_string(self.warning)),
            info: Some(color_to_string(self.info)),
            hint: Some(color_to_string(self.hint)),
        }
    }

    fn from_raw(raw: &RawTheme, base: &Theme) -> Theme {
        let mut t = base.clone();
        if let Some(n) = &raw.name {
            if !n.is_empty() {
                t.name = n.clone();
            }
        }
        macro_rules! apply {
            ($f:ident) => {
                if let Some(v) = &raw.$f {
                    if let Ok(c) = parse_color(v) {
                        t.$f = c;
                    }
                }
            };
        }
        apply!(bg);
        apply!(fg);
        apply!(current_line_bg);
        apply!(gutter_bg);
        apply!(gutter_fg);
        apply!(gutter_active_fg);
        apply!(keyword);
        apply!(type_);
        apply!(number);
        apply!(string);
        apply!(comment);
        apply!(operator);
        apply!(function);
        apply!(constant);
        apply!(punctuation);
        apply!(selection_bg);
        apply!(selection_fg);
        apply!(block_selection_bg);
        apply!(block_selection_fg);
        apply!(bracket_match_bg);
        apply!(bracket_match_fg);
        apply!(cursor_fg);
        apply!(cursor_bg);
        apply!(status_normal_bg);
        apply!(status_normal_fg);
        apply!(status_visual_bg);
        apply!(status_visual_fg);
        apply!(status_search_bg);
        apply!(status_search_fg);
        apply!(status_command_bg);
        apply!(status_command_fg);
        apply!(status_menu_bg);
        apply!(status_menu_fg);
        apply!(message_bg);
        apply!(message_fg);
        apply!(menu_bg);
        apply!(menu_fg);
        apply!(menu_selected_bg);
        apply!(menu_selected_fg);
        apply!(menu_border);
        apply!(search_bg);
        apply!(search_fg);
        apply!(search_current_bg);
        apply!(search_current_fg);
        apply!(tab_bar_bg);
        apply!(tab_bar_fg);
        apply!(tab_active_bg);
        apply!(tab_active_fg);
        apply!(tab_modified_fg);
        apply!(whitespace);
        apply!(indent_guide);
        apply!(error);
        apply!(warning);
        apply!(info);
        apply!(hint);
        t
    }

    fn from_json_with_base(s: &str, base: &Theme, name_hint: Option<&str>) -> Result<Theme> {
        let raw: RawTheme = serde_json::from_str(s)
            .map_err(|e| Error::Message(format!("theme parse error: {}", e)))?;
        let mut theme = Theme::from_raw(&raw, base);
        if raw.name.is_none() {
            if let Some(n) = name_hint {
                theme.name = n.to_string();
            }
        }
        Ok(theme)
    }

    pub fn from_json(s: &str, name_hint: Option<&str>) -> Result<Theme> {
        Self::from_json_with_base(s, &default_theme(), name_hint)
    }

    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string_pretty(&self.to_raw())
            .map_err(|e| Error::Message(format!("theme serialize error: {}", e)))
    }
}

pub fn builtin_names() -> &'static [&'static str] {
    &[
        "default",
        "solarized-dark",
        "solarized-light",
        "monokai",
        "dracula",
        "nord",
        "gruvbox",
        "one-dark",
        "tokyo-night",
        "tokyo-night-storm",
        "catppuccin-mocha",
        "catppuccin-latte",
        "rose-pine",
        "everforest",
        "ayu-dark",
        "kanagawa",
    ]
}

pub fn default_theme() -> Theme {
    Theme {
        name: "default".into(),
        bg: Color::Reset,
        fg: Color::Reset,
        current_line_bg: Color::Reset,
        gutter_bg: Color::Reset,
        gutter_fg: Color::DarkGrey,
        gutter_active_fg: Color::Grey,
        keyword: Color::Cyan,
        type_: Color::Blue,
        number: Color::Magenta,
        string: Color::Yellow,
        comment: Color::DarkGrey,
        operator: Color::Red,
        function: Color::Green,
        constant: Color::Magenta,
        punctuation: Color::Reset,
        selection_bg: Color::Grey,
        selection_fg: Color::Black,
        block_selection_bg: Color::DarkGrey,
        block_selection_fg: Color::White,
        bracket_match_bg: Color::DarkCyan,
        bracket_match_fg: Color::White,
        cursor_fg: Color::Black,
        cursor_bg: Color::White,
        status_normal_bg: Color::Blue,
        status_normal_fg: Color::White,
        status_visual_bg: Color::Magenta,
        status_visual_fg: Color::White,
        status_search_bg: Color::Green,
        status_search_fg: Color::Black,
        status_command_bg: Color::Cyan,
        status_command_fg: Color::Black,
        status_menu_bg: Color::Cyan,
        status_menu_fg: Color::Black,
        message_bg: Color::Reset,
        message_fg: Color::Reset,
        menu_bg: Color::DarkGrey,
        menu_fg: Color::White,
        menu_selected_bg: Color::Cyan,
        menu_selected_fg: Color::Black,
        menu_border: Color::Grey,
        search_bg: Color::Yellow,
        search_fg: Color::Black,
        search_current_bg: Color::DarkYellow,
        search_current_fg: Color::Black,
        tab_bar_bg: Color::DarkGrey,
        tab_bar_fg: Color::Grey,
        tab_active_bg: Color::Blue,
        tab_active_fg: Color::White,
        tab_modified_fg: Color::Yellow,
        whitespace: Color::DarkGrey,
        indent_guide: Color::DarkGrey,
        error: Color::Red,
        warning: Color::Yellow,
        info: Color::Cyan,
        hint: Color::DarkCyan,
    }
}

fn solarized_dark() -> Theme {
    Theme {
        name: "solarized-dark".into(),
        bg: rgb(0x00, 0x2b, 0x36),
        fg: rgb(0x83, 0x94, 0x96),
        current_line_bg: rgb(0x07, 0x36, 0x42),
        gutter_bg: rgb(0x00, 0x2b, 0x36),
        gutter_fg: rgb(0x58, 0x6e, 0x75),
        gutter_active_fg: rgb(0x93, 0xa1, 0xa1),
        keyword: rgb(0x85, 0x99, 0x00),
        type_: rgb(0xb5, 0x89, 0x00),
        number: rgb(0xd3, 0x36, 0x82),
        string: rgb(0x2a, 0xa1, 0x98),
        comment: rgb(0x58, 0x6e, 0x75),
        operator: rgb(0x85, 0x99, 0x00),
        function: rgb(0x26, 0x8b, 0xd2),
        constant: rgb(0xcb, 0x4b, 0x16),
        punctuation: rgb(0x93, 0xa1, 0xa1),
        selection_bg: rgb(0x07, 0x36, 0x42),
        selection_fg: rgb(0x93, 0xa1, 0xa1),
        block_selection_bg: rgb(0x58, 0x6e, 0x75),
        block_selection_fg: rgb(0xfd, 0xf6, 0xe3),
        bracket_match_bg: rgb(0x58, 0x6e, 0x75),
        bracket_match_fg: rgb(0xfd, 0xf6, 0xe3),
        cursor_fg: rgb(0x00, 0x2b, 0x36),
        cursor_bg: rgb(0x93, 0xa1, 0xa1),
        status_normal_bg: rgb(0x07, 0x36, 0x42),
        status_normal_fg: rgb(0x93, 0xa1, 0xa1),
        status_visual_bg: rgb(0x6c, 0x71, 0xc4),
        status_visual_fg: rgb(0xfd, 0xf6, 0xe3),
        status_search_bg: rgb(0xb5, 0x89, 0x00),
        status_search_fg: rgb(0x00, 0x2b, 0x36),
        status_command_bg: rgb(0x85, 0x99, 0x00),
        status_command_fg: rgb(0x00, 0x2b, 0x36),
        status_menu_bg: rgb(0x07, 0x36, 0x42),
        status_menu_fg: rgb(0x93, 0xa1, 0xa1),
        message_bg: rgb(0x07, 0x36, 0x42),
        message_fg: rgb(0x93, 0xa1, 0xa1),
        menu_bg: rgb(0x07, 0x36, 0x42),
        menu_fg: rgb(0x93, 0xa1, 0xa1),
        menu_selected_bg: rgb(0x26, 0x8b, 0xd2),
        menu_selected_fg: rgb(0xfd, 0xf6, 0xe3),
        menu_border: rgb(0x58, 0x6e, 0x75),
        search_bg: rgb(0xb5, 0x89, 0x00),
        search_fg: rgb(0x00, 0x2b, 0x36),
        search_current_bg: rgb(0xd3, 0x36, 0x82),
        search_current_fg: rgb(0xfd, 0xf6, 0xe3),
        tab_bar_bg: rgb(0x07, 0x36, 0x42),
        tab_bar_fg: rgb(0x58, 0x6e, 0x75),
        tab_active_bg: rgb(0x26, 0x8b, 0xd2),
        tab_active_fg: rgb(0xfd, 0xf6, 0xe3),
        tab_modified_fg: rgb(0xb5, 0x89, 0x00),
        whitespace: rgb(0x58, 0x6e, 0x75),
        indent_guide: rgb(0x07, 0x36, 0x42),
        error: rgb(0xdc, 0x32, 0x2f),
        warning: rgb(0xb5, 0x89, 0x00),
        info: rgb(0x26, 0x8b, 0xd2),
        hint: rgb(0x2a, 0xa1, 0x98),
    }
}

fn solarized_light() -> Theme {
    Theme {
        name: "solarized-light".into(),
        bg: rgb(0xfd, 0xf6, 0xe3),
        fg: rgb(0x65, 0x7b, 0x83),
        current_line_bg: rgb(0xee, 0xe8, 0xd5),
        gutter_bg: rgb(0xfd, 0xf6, 0xe3),
        gutter_fg: rgb(0x93, 0xa1, 0xa1),
        gutter_active_fg: rgb(0x65, 0x7b, 0x83),
        keyword: rgb(0x85, 0x99, 0x00),
        type_: rgb(0xb5, 0x89, 0x00),
        number: rgb(0xd3, 0x36, 0x82),
        string: rgb(0x2a, 0xa1, 0x98),
        comment: rgb(0x93, 0xa1, 0xa1),
        operator: rgb(0x85, 0x99, 0x00),
        function: rgb(0x26, 0x8b, 0xd2),
        constant: rgb(0xcb, 0x4b, 0x16),
        punctuation: rgb(0x65, 0x7b, 0x83),
        selection_bg: rgb(0xee, 0xe8, 0xd5),
        selection_fg: rgb(0x65, 0x7b, 0x83),
        block_selection_bg: rgb(0x93, 0xa1, 0xa1),
        block_selection_fg: rgb(0xfd, 0xf6, 0xe3),
        bracket_match_bg: rgb(0x93, 0xa1, 0xa1),
        bracket_match_fg: rgb(0xfd, 0xf6, 0xe3),
        cursor_fg: rgb(0xfd, 0xf6, 0xe3),
        cursor_bg: rgb(0x65, 0x7b, 0x83),
        status_normal_bg: rgb(0xee, 0xe8, 0xd5),
        status_normal_fg: rgb(0x65, 0x7b, 0x83),
        status_visual_bg: rgb(0x6c, 0x71, 0xc4),
        status_visual_fg: rgb(0xfd, 0xf6, 0xe3),
        status_search_bg: rgb(0xb5, 0x89, 0x00),
        status_search_fg: rgb(0xfd, 0xf6, 0xe3),
        status_command_bg: rgb(0x85, 0x99, 0x00),
        status_command_fg: rgb(0xfd, 0xf6, 0xe3),
        status_menu_bg: rgb(0xee, 0xe8, 0xd5),
        status_menu_fg: rgb(0x65, 0x7b, 0x83),
        message_bg: rgb(0xee, 0xe8, 0xd5),
        message_fg: rgb(0x65, 0x7b, 0x83),
        menu_bg: rgb(0xee, 0xe8, 0xd5),
        menu_fg: rgb(0x65, 0x7b, 0x83),
        menu_selected_bg: rgb(0x26, 0x8b, 0xd2),
        menu_selected_fg: rgb(0xfd, 0xf6, 0xe3),
        menu_border: rgb(0x93, 0xa1, 0xa1),
        search_bg: rgb(0xb5, 0x89, 0x00),
        search_fg: rgb(0xfd, 0xf6, 0xe3),
        search_current_bg: rgb(0xd3, 0x36, 0x82),
        search_current_fg: rgb(0xfd, 0xf6, 0xe3),
        tab_bar_bg: rgb(0xee, 0xe8, 0xd5),
        tab_bar_fg: rgb(0x93, 0xa1, 0xa1),
        tab_active_bg: rgb(0x26, 0x8b, 0xd2),
        tab_active_fg: rgb(0xfd, 0xf6, 0xe3),
        tab_modified_fg: rgb(0xb5, 0x89, 0x00),
        whitespace: rgb(0x93, 0xa1, 0xa1),
        indent_guide: rgb(0xee, 0xe8, 0xd5),
        error: rgb(0xdc, 0x32, 0x2f),
        warning: rgb(0xb5, 0x89, 0x00),
        info: rgb(0x26, 0x8b, 0xd2),
        hint: rgb(0x2a, 0xa1, 0x98),
    }
}

fn monokai() -> Theme {
    Theme {
        name: "monokai".into(),
        bg: rgb(0x27, 0x28, 0x22),
        fg: rgb(0xf8, 0xf8, 0xf2),
        current_line_bg: rgb(0x3e, 0x3d, 0x32),
        gutter_bg: rgb(0x27, 0x28, 0x22),
        gutter_fg: rgb(0x75, 0x71, 0x5e),
        gutter_active_fg: rgb(0xf8, 0xf8, 0xf2),
        keyword: rgb(0xf9, 0x26, 0x72),
        type_: rgb(0x66, 0xd9, 0xef),
        number: rgb(0xae, 0x81, 0xff),
        string: rgb(0xe6, 0xdb, 0x74),
        comment: rgb(0x75, 0x71, 0x5e),
        operator: rgb(0xf9, 0x26, 0x72),
        function: rgb(0xa6, 0xe2, 0x2e),
        constant: rgb(0xae, 0x81, 0xff),
        punctuation: rgb(0xf8, 0xf8, 0xf2),
        selection_bg: rgb(0x49, 0x48, 0x3e),
        selection_fg: rgb(0xf8, 0xf8, 0xf2),
        block_selection_bg: rgb(0x75, 0x71, 0x5e),
        block_selection_fg: rgb(0x27, 0x28, 0x22),
        bracket_match_bg: rgb(0xfd, 0x97, 0x1f),
        bracket_match_fg: rgb(0x27, 0x28, 0x22),
        cursor_fg: rgb(0x27, 0x28, 0x22),
        cursor_bg: rgb(0xf8, 0xf8, 0xf2),
        status_normal_bg: rgb(0x3e, 0x3d, 0x32),
        status_normal_fg: rgb(0xf8, 0xf8, 0xf2),
        status_visual_bg: rgb(0xae, 0x81, 0xff),
        status_visual_fg: rgb(0x27, 0x28, 0x22),
        status_search_bg: rgb(0xe6, 0xdb, 0x74),
        status_search_fg: rgb(0x27, 0x28, 0x22),
        status_command_bg: rgb(0xa6, 0xe2, 0x2e),
        status_command_fg: rgb(0x27, 0x28, 0x22),
        status_menu_bg: rgb(0x3e, 0x3d, 0x32),
        status_menu_fg: rgb(0xf8, 0xf8, 0xf2),
        message_bg: rgb(0x3e, 0x3d, 0x32),
        message_fg: rgb(0xf8, 0xf8, 0xf2),
        menu_bg: rgb(0x3e, 0x3d, 0x32),
        menu_fg: rgb(0xf8, 0xf8, 0xf2),
        menu_selected_bg: rgb(0xf9, 0x26, 0x72),
        menu_selected_fg: rgb(0xf8, 0xf8, 0xf2),
        menu_border: rgb(0x75, 0x71, 0x5e),
        search_bg: rgb(0xe6, 0xdb, 0x74),
        search_fg: rgb(0x27, 0x28, 0x22),
        search_current_bg: rgb(0xf9, 0x26, 0x72),
        search_current_fg: rgb(0xf8, 0xf8, 0xf2),
        tab_bar_bg: rgb(0x3e, 0x3d, 0x32),
        tab_bar_fg: rgb(0x75, 0x71, 0x5e),
        tab_active_bg: rgb(0xf9, 0x26, 0x72),
        tab_active_fg: rgb(0xf8, 0xf8, 0xf2),
        tab_modified_fg: rgb(0xe6, 0xdb, 0x74),
        whitespace: rgb(0x75, 0x71, 0x5e),
        indent_guide: rgb(0x3e, 0x3d, 0x32),
        error: rgb(0xf9, 0x26, 0x72),
        warning: rgb(0xfd, 0x97, 0x1f),
        info: rgb(0x66, 0xd9, 0xef),
        hint: rgb(0xa6, 0xe2, 0x2e),
    }
}

fn dracula() -> Theme {
    Theme {
        name: "dracula".into(),
        bg: rgb(0x28, 0x2a, 0x36),
        fg: rgb(0xf8, 0xf8, 0xf2),
        current_line_bg: rgb(0x44, 0x47, 0x5a),
        gutter_bg: rgb(0x28, 0x2a, 0x36),
        gutter_fg: rgb(0x62, 0x72, 0xa4),
        gutter_active_fg: rgb(0xf8, 0xf8, 0xf2),
        keyword: rgb(0xff, 0x79, 0xc6),
        type_: rgb(0x8b, 0xe9, 0xfd),
        number: rgb(0xbd, 0x93, 0xf9),
        string: rgb(0xf1, 0xfa, 0x8c),
        comment: rgb(0x62, 0x72, 0xa4),
        operator: rgb(0xff, 0x79, 0xc6),
        function: rgb(0x50, 0xfa, 0x7b),
        constant: rgb(0xbd, 0x93, 0xf9),
        punctuation: rgb(0xf8, 0xf8, 0xf2),
        selection_bg: rgb(0x44, 0x47, 0x5a),
        selection_fg: rgb(0xf8, 0xf8, 0xf2),
        block_selection_bg: rgb(0x62, 0x72, 0xa4),
        block_selection_fg: rgb(0x28, 0x2a, 0x36),
        bracket_match_bg: rgb(0xff, 0xb8, 0x6c),
        bracket_match_fg: rgb(0x28, 0x2a, 0x36),
        cursor_fg: rgb(0x28, 0x2a, 0x36),
        cursor_bg: rgb(0xf8, 0xf8, 0xf2),
        status_normal_bg: rgb(0x44, 0x47, 0x5a),
        status_normal_fg: rgb(0xf8, 0xf8, 0xf2),
        status_visual_bg: rgb(0xbd, 0x93, 0xf9),
        status_visual_fg: rgb(0x28, 0x2a, 0x36),
        status_search_bg: rgb(0xf1, 0xfa, 0x8c),
        status_search_fg: rgb(0x28, 0x2a, 0x36),
        status_command_bg: rgb(0x50, 0xfa, 0x7b),
        status_command_fg: rgb(0x28, 0x2a, 0x36),
        status_menu_bg: rgb(0x44, 0x47, 0x5a),
        status_menu_fg: rgb(0xf8, 0xf8, 0xf2),
        message_bg: rgb(0x44, 0x47, 0x5a),
        message_fg: rgb(0xf8, 0xf8, 0xf2),
        menu_bg: rgb(0x44, 0x47, 0x5a),
        menu_fg: rgb(0xf8, 0xf8, 0xf2),
        menu_selected_bg: rgb(0xff, 0x79, 0xc6),
        menu_selected_fg: rgb(0x28, 0x2a, 0x36),
        menu_border: rgb(0x62, 0x72, 0xa4),
        search_bg: rgb(0xf1, 0xfa, 0x8c),
        search_fg: rgb(0x28, 0x2a, 0x36),
        search_current_bg: rgb(0xff, 0x79, 0xc6),
        search_current_fg: rgb(0x28, 0x2a, 0x36),
        tab_bar_bg: rgb(0x44, 0x47, 0x5a),
        tab_bar_fg: rgb(0x62, 0x72, 0xa4),
        tab_active_bg: rgb(0xbd, 0x93, 0xf9),
        tab_active_fg: rgb(0x28, 0x2a, 0x36),
        tab_modified_fg: rgb(0xf1, 0xfa, 0x8c),
        whitespace: rgb(0x62, 0x72, 0xa4),
        indent_guide: rgb(0x44, 0x47, 0x5a),
        error: rgb(0xff, 0x55, 0x55),
        warning: rgb(0xff, 0xb8, 0x6c),
        info: rgb(0x8b, 0xe9, 0xfd),
        hint: rgb(0x50, 0xfa, 0x7b),
    }
}

fn nord() -> Theme {
    Theme {
        name: "nord".into(),
        bg: rgb(0x2e, 0x34, 0x40),
        fg: rgb(0xd8, 0xde, 0xe9),
        current_line_bg: rgb(0x3b, 0x42, 0x52),
        gutter_bg: rgb(0x2e, 0x34, 0x40),
        gutter_fg: rgb(0x4c, 0x56, 0x6a),
        gutter_active_fg: rgb(0xd8, 0xde, 0xe9),
        keyword: rgb(0x81, 0xa1, 0xc1),
        type_: rgb(0x8f, 0xbc, 0xbb),
        number: rgb(0xb4, 0x8e, 0xad),
        string: rgb(0xa3, 0xbe, 0x8c),
        comment: rgb(0x4c, 0x56, 0x6a),
        operator: rgb(0x81, 0xa1, 0xc1),
        function: rgb(0x88, 0xc0, 0xd0),
        constant: rgb(0xb4, 0x8e, 0xad),
        punctuation: rgb(0xec, 0xef, 0xf4),
        selection_bg: rgb(0x43, 0x4c, 0x5e),
        selection_fg: rgb(0xec, 0xef, 0xf4),
        block_selection_bg: rgb(0x4c, 0x56, 0x6a),
        block_selection_fg: rgb(0xec, 0xef, 0xf4),
        bracket_match_bg: rgb(0x88, 0xc0, 0xd0),
        bracket_match_fg: rgb(0x2e, 0x34, 0x40),
        cursor_fg: rgb(0x2e, 0x34, 0x40),
        cursor_bg: rgb(0xd8, 0xde, 0xe9),
        status_normal_bg: rgb(0x3b, 0x42, 0x52),
        status_normal_fg: rgb(0xd8, 0xde, 0xe9),
        status_visual_bg: rgb(0xb4, 0x8e, 0xad),
        status_visual_fg: rgb(0x2e, 0x34, 0x40),
        status_search_bg: rgb(0xeb, 0xcb, 0x8b),
        status_search_fg: rgb(0x2e, 0x34, 0x40),
        status_command_bg: rgb(0xa3, 0xbe, 0x8c),
        status_command_fg: rgb(0x2e, 0x34, 0x40),
        status_menu_bg: rgb(0x3b, 0x42, 0x52),
        status_menu_fg: rgb(0xd8, 0xde, 0xe9),
        message_bg: rgb(0x3b, 0x42, 0x52),
        message_fg: rgb(0xd8, 0xde, 0xe9),
        menu_bg: rgb(0x3b, 0x42, 0x52),
        menu_fg: rgb(0xd8, 0xde, 0xe9),
        menu_selected_bg: rgb(0x81, 0xa1, 0xc1),
        menu_selected_fg: rgb(0x2e, 0x34, 0x40),
        menu_border: rgb(0x4c, 0x56, 0x6a),
        search_bg: rgb(0xeb, 0xcb, 0x8b),
        search_fg: rgb(0x2e, 0x34, 0x40),
        search_current_bg: rgb(0xd0, 0x87, 0x70),
        search_current_fg: rgb(0x2e, 0x34, 0x40),
        tab_bar_bg: rgb(0x3b, 0x42, 0x52),
        tab_bar_fg: rgb(0x4c, 0x56, 0x6a),
        tab_active_bg: rgb(0x88, 0xc0, 0xd0),
        tab_active_fg: rgb(0x2e, 0x34, 0x40),
        tab_modified_fg: rgb(0xeb, 0xcb, 0x8b),
        whitespace: rgb(0x4c, 0x56, 0x6a),
        indent_guide: rgb(0x3b, 0x42, 0x52),
        error: rgb(0xbf, 0x61, 0x6a),
        warning: rgb(0xeb, 0xcb, 0x8b),
        info: rgb(0x88, 0xc0, 0xd0),
        hint: rgb(0xa3, 0xbe, 0x8c),
    }
}

fn gruvbox() -> Theme {
    Theme {
        name: "gruvbox".into(),
        bg: rgb(0x28, 0x28, 0x28),
        fg: rgb(0xeb, 0xdb, 0xb2),
        current_line_bg: rgb(0x3c, 0x38, 0x36),
        gutter_bg: rgb(0x28, 0x28, 0x28),
        gutter_fg: rgb(0x7c, 0x6f, 0x64),
        gutter_active_fg: rgb(0xeb, 0xdb, 0xb2),
        keyword: rgb(0xfb, 0x49, 0x34),
        type_: rgb(0xfa, 0xbd, 0x2f),
        number: rgb(0xd3, 0x86, 0x9c),
        string: rgb(0xb8, 0xbb, 0x26),
        comment: rgb(0x92, 0x83, 0x74),
        operator: rgb(0xfb, 0x49, 0x34),
        function: rgb(0x8e, 0xc0, 0x7c),
        constant: rgb(0xd3, 0x86, 0x9c),
        punctuation: rgb(0xeb, 0xdb, 0xb2),
        selection_bg: rgb(0x50, 0x49, 0x45),
        selection_fg: rgb(0xeb, 0xdb, 0xb2),
        block_selection_bg: rgb(0x7c, 0x6f, 0x64),
        block_selection_fg: rgb(0xfb, 0xf1, 0xc7),
        bracket_match_bg: rgb(0xfe, 0x80, 0x19),
        bracket_match_fg: rgb(0x28, 0x28, 0x28),
        cursor_fg: rgb(0x28, 0x28, 0x28),
        cursor_bg: rgb(0xeb, 0xdb, 0xb2),
        status_normal_bg: rgb(0x3c, 0x38, 0x36),
        status_normal_fg: rgb(0xeb, 0xdb, 0xb2),
        status_visual_bg: rgb(0xd3, 0x86, 0x9c),
        status_visual_fg: rgb(0x28, 0x28, 0x28),
        status_search_bg: rgb(0xfa, 0xbd, 0x2f),
        status_search_fg: rgb(0x28, 0x28, 0x28),
        status_command_bg: rgb(0xb8, 0xbb, 0x26),
        status_command_fg: rgb(0x28, 0x28, 0x28),
        status_menu_bg: rgb(0x3c, 0x38, 0x36),
        status_menu_fg: rgb(0xeb, 0xdb, 0xb2),
        message_bg: rgb(0x3c, 0x38, 0x36),
        message_fg: rgb(0xeb, 0xdb, 0xb2),
        menu_bg: rgb(0x3c, 0x38, 0x36),
        menu_fg: rgb(0xeb, 0xdb, 0xb2),
        menu_selected_bg: rgb(0xfb, 0x49, 0x34),
        menu_selected_fg: rgb(0xeb, 0xdb, 0xb2),
        menu_border: rgb(0x7c, 0x6f, 0x64),
        search_bg: rgb(0xfa, 0xbd, 0x2f),
        search_fg: rgb(0x28, 0x28, 0x28),
        search_current_bg: rgb(0xfb, 0x49, 0x34),
        search_current_fg: rgb(0xeb, 0xdb, 0xb2),
        tab_bar_bg: rgb(0x3c, 0x38, 0x36),
        tab_bar_fg: rgb(0x7c, 0x6f, 0x64),
        tab_active_bg: rgb(0xfb, 0x49, 0x34),
        tab_active_fg: rgb(0xeb, 0xdb, 0xb2),
        tab_modified_fg: rgb(0xfa, 0xbd, 0x2f),
        whitespace: rgb(0x7c, 0x6f, 0x64),
        indent_guide: rgb(0x3c, 0x38, 0x36),
        error: rgb(0xfb, 0x49, 0x34),
        warning: rgb(0xfa, 0xbd, 0x2f),
        info: rgb(0x83, 0xa5, 0x98),
        hint: rgb(0x8e, 0xc0, 0x7c),
    }
}

fn one_dark() -> Theme {
    Theme {
        name: "one-dark".into(),
        bg: rgb(0x28, 0x2c, 0x34),
        fg: rgb(0xab, 0xb2, 0xbf),
        current_line_bg: rgb(0x2c, 0x31, 0x3c),
        gutter_bg: rgb(0x28, 0x2c, 0x34),
        gutter_fg: rgb(0x5c, 0x63, 0x70),
        gutter_active_fg: rgb(0xab, 0xb2, 0xbf),
        keyword: rgb(0xc6, 0x78, 0xdd),
        type_: rgb(0xe5, 0xc0, 0x7b),
        number: rgb(0xd1, 0x9a, 0x66),
        string: rgb(0x98, 0xc3, 0x79),
        comment: rgb(0x5c, 0x63, 0x70),
        operator: rgb(0x56, 0xb6, 0xc2),
        function: rgb(0x61, 0xaf, 0xef),
        constant: rgb(0xd1, 0x9a, 0x66),
        punctuation: rgb(0xab, 0xb2, 0xbf),
        selection_bg: rgb(0x3e, 0x44, 0x51),
        selection_fg: rgb(0xab, 0xb2, 0xbf),
        block_selection_bg: rgb(0x5c, 0x63, 0x70),
        block_selection_fg: rgb(0xab, 0xb2, 0xbf),
        bracket_match_bg: rgb(0x56, 0xb6, 0xc2),
        bracket_match_fg: rgb(0x28, 0x2c, 0x34),
        cursor_fg: rgb(0x28, 0x2c, 0x34),
        cursor_bg: rgb(0x52, 0x8b, 0xeb),
        status_normal_bg: rgb(0x2c, 0x31, 0x3c),
        status_normal_fg: rgb(0xab, 0xb2, 0xbf),
        status_visual_bg: rgb(0xc6, 0x78, 0xdd),
        status_visual_fg: rgb(0x28, 0x2c, 0x34),
        status_search_bg: rgb(0xe5, 0xc0, 0x7b),
        status_search_fg: rgb(0x28, 0x2c, 0x34),
        status_command_bg: rgb(0x98, 0xc3, 0x79),
        status_command_fg: rgb(0x28, 0x2c, 0x34),
        status_menu_bg: rgb(0x2c, 0x31, 0x3c),
        status_menu_fg: rgb(0xab, 0xb2, 0xbf),
        message_bg: rgb(0x2c, 0x31, 0x3c),
        message_fg: rgb(0xab, 0xb2, 0xbf),
        menu_bg: rgb(0x2c, 0x31, 0x3c),
        menu_fg: rgb(0xab, 0xb2, 0xbf),
        menu_selected_bg: rgb(0x61, 0xaf, 0xef),
        menu_selected_fg: rgb(0x28, 0x2c, 0x34),
        menu_border: rgb(0x5c, 0x63, 0x70),
        search_bg: rgb(0xe5, 0xc0, 0x7b),
        search_fg: rgb(0x28, 0x2c, 0x34),
        search_current_bg: rgb(0xd1, 0x9a, 0x66),
        search_current_fg: rgb(0x28, 0x2c, 0x34),
        tab_bar_bg: rgb(0x2c, 0x31, 0x3c),
        tab_bar_fg: rgb(0x5c, 0x63, 0x70),
        tab_active_bg: rgb(0x61, 0xaf, 0xef),
        tab_active_fg: rgb(0x28, 0x2c, 0x34),
        tab_modified_fg: rgb(0xe5, 0xc0, 0x7b),
        whitespace: rgb(0x5c, 0x63, 0x70),
        indent_guide: rgb(0x2c, 0x31, 0x3c),
        error: rgb(0xe0, 0x6c, 0x75),
        warning: rgb(0xe5, 0xc0, 0x7b),
        info: rgb(0x56, 0xb6, 0xc2),
        hint: rgb(0x98, 0xc3, 0x79),
    }
}

fn tokyo_night() -> Theme {
    Theme {
        name: "tokyo-night".into(),
        bg: rgb(0x1a, 0x1b, 0x26),
        fg: rgb(0xc0, 0xca, 0xf5),
        current_line_bg: rgb(0x24, 0x28, 0x3b),
        gutter_bg: rgb(0x1a, 0x1b, 0x26),
        gutter_fg: rgb(0x3b, 0x42, 0x67),
        gutter_active_fg: rgb(0xc0, 0xca, 0xf5),
        keyword: rgb(0xbb, 0x9a, 0xf7),
        type_: rgb(0x2a, 0xc3, 0xde),
        number: rgb(0xff, 0x9e, 0x64),
        string: rgb(0x9e, 0xce, 0x6a),
        comment: rgb(0x56, 0x5f, 0x89),
        operator: rgb(0x89, 0xdd, 0xff),
        function: rgb(0x7a, 0xa2, 0xf7),
        constant: rgb(0xff, 0x9e, 0x64),
        punctuation: rgb(0xc0, 0xca, 0xf5),
        selection_bg: rgb(0x33, 0x40, 0x67),
        selection_fg: rgb(0xc0, 0xca, 0xf5),
        block_selection_bg: rgb(0x56, 0x5f, 0x89),
        block_selection_fg: rgb(0xc0, 0xca, 0xf5),
        bracket_match_bg: rgb(0x7a, 0xa2, 0xf7),
        bracket_match_fg: rgb(0x1a, 0x1b, 0x26),
        cursor_fg: rgb(0x1a, 0x1b, 0x26),
        cursor_bg: rgb(0xc0, 0xca, 0xf5),
        status_normal_bg: rgb(0x24, 0x28, 0x3b),
        status_normal_fg: rgb(0xc0, 0xca, 0xf5),
        status_visual_bg: rgb(0xbb, 0x9a, 0xf7),
        status_visual_fg: rgb(0x1a, 0x1b, 0x26),
        status_search_bg: rgb(0xff, 0x9e, 0x64),
        status_search_fg: rgb(0x1a, 0x1b, 0x26),
        status_command_bg: rgb(0x9e, 0xce, 0x6a),
        status_command_fg: rgb(0x1a, 0x1b, 0x26),
        status_menu_bg: rgb(0x24, 0x28, 0x3b),
        status_menu_fg: rgb(0xc0, 0xca, 0xf5),
        message_bg: rgb(0x24, 0x28, 0x3b),
        message_fg: rgb(0xc0, 0xca, 0xf5),
        menu_bg: rgb(0x24, 0x28, 0x3b),
        menu_fg: rgb(0xc0, 0xca, 0xf5),
        menu_selected_bg: rgb(0x7a, 0xa2, 0xf7),
        menu_selected_fg: rgb(0x1a, 0x1b, 0x26),
        menu_border: rgb(0x3b, 0x42, 0x67),
        search_bg: rgb(0xff, 0x9e, 0x64),
        search_fg: rgb(0x1a, 0x1b, 0x26),
        search_current_bg: rgb(0xbb, 0x9a, 0xf7),
        search_current_fg: rgb(0x1a, 0x1b, 0x26),
        tab_bar_bg: rgb(0x24, 0x28, 0x3b),
        tab_bar_fg: rgb(0x3b, 0x42, 0x67),
        tab_active_bg: rgb(0x7a, 0xa2, 0xf7),
        tab_active_fg: rgb(0x1a, 0x1b, 0x26),
        tab_modified_fg: rgb(0xff, 0x9e, 0x64),
        whitespace: rgb(0x3b, 0x42, 0x67),
        indent_guide: rgb(0x24, 0x28, 0x3b),
        error: rgb(0xf7, 0x76, 0x8e),
        warning: rgb(0xe0, 0xaf, 0x68),
        info: rgb(0x2a, 0xc3, 0xde),
        hint: rgb(0x9e, 0xce, 0x6a),
    }
}

fn tokyo_night_storm() -> Theme {
    let mut t = tokyo_night();
    t.name = "tokyo-night-storm".into();
    t.bg = rgb(0x24, 0x28, 0x3b);
    t.current_line_bg = rgb(0x2f, 0x35, 0x4f);
    t.gutter_bg = rgb(0x24, 0x28, 0x3b);
    t.status_normal_bg = rgb(0x2f, 0x35, 0x4f);
    t.tab_bar_bg = rgb(0x2f, 0x35, 0x4f);
    t.menu_bg = rgb(0x2f, 0x35, 0x4f);
    t.message_bg = rgb(0x2f, 0x35, 0x4f);
    t.indent_guide = rgb(0x2f, 0x35, 0x4f);
    t
}

fn catppuccin_mocha() -> Theme {
    Theme {
        name: "catppuccin-mocha".into(),
        bg: rgb(0x1e, 0x1e, 0x2e),
        fg: rgb(0xcd, 0xd6, 0xf4),
        current_line_bg: rgb(0x31, 0x32, 0x44),
        gutter_bg: rgb(0x1e, 0x1e, 0x2e),
        gutter_fg: rgb(0x6c, 0x70, 0x86),
        gutter_active_fg: rgb(0xcd, 0xd6, 0xf4),
        keyword: rgb(0xcb, 0xa6, 0xf7),
        type_: rgb(0x89, 0xb4, 0xfa),
        number: rgb(0xfa, 0xb3, 0x87),
        string: rgb(0xa6, 0xe3, 0xa1),
        comment: rgb(0x6c, 0x70, 0x86),
        operator: rgb(0x89, 0xdd, 0xeb),
        function: rgb(0x89, 0xb4, 0xfa),
        constant: rgb(0xfa, 0xb3, 0x87),
        punctuation: rgb(0xba, 0xc2, 0xde),
        selection_bg: rgb(0x58, 0x5b, 0x70),
        selection_fg: rgb(0xcd, 0xd6, 0xf4),
        block_selection_bg: rgb(0x6c, 0x70, 0x86),
        block_selection_fg: rgb(0xcd, 0xd6, 0xf4),
        bracket_match_bg: rgb(0xf5, 0xc2, 0xe7),
        bracket_match_fg: rgb(0x1e, 0x1e, 0x2e),
        cursor_fg: rgb(0x1e, 0x1e, 0x2e),
        cursor_bg: rgb(0xf5, 0xe0, 0xdc),
        status_normal_bg: rgb(0x31, 0x32, 0x44),
        status_normal_fg: rgb(0xcd, 0xd6, 0xf4),
        status_visual_bg: rgb(0xcb, 0xa6, 0xf7),
        status_visual_fg: rgb(0x1e, 0x1e, 0x2e),
        status_search_bg: rgb(0xf9, 0xe2, 0xaf),
        status_search_fg: rgb(0x1e, 0x1e, 0x2e),
        status_command_bg: rgb(0xa6, 0xe3, 0xa1),
        status_command_fg: rgb(0x1e, 0x1e, 0x2e),
        status_menu_bg: rgb(0x31, 0x32, 0x44),
        status_menu_fg: rgb(0xcd, 0xd6, 0xf4),
        message_bg: rgb(0x31, 0x32, 0x44),
        message_fg: rgb(0xcd, 0xd6, 0xf4),
        menu_bg: rgb(0x31, 0x32, 0x44),
        menu_fg: rgb(0xcd, 0xd6, 0xf4),
        menu_selected_bg: rgb(0x89, 0xb4, 0xfa),
        menu_selected_fg: rgb(0x1e, 0x1e, 0x2e),
        menu_border: rgb(0x6c, 0x70, 0x86),
        search_bg: rgb(0xf9, 0xe2, 0xaf),
        search_fg: rgb(0x1e, 0x1e, 0x2e),
        search_current_bg: rgb(0xfa, 0xb3, 0x87),
        search_current_fg: rgb(0x1e, 0x1e, 0x2e),
        tab_bar_bg: rgb(0x31, 0x32, 0x44),
        tab_bar_fg: rgb(0x6c, 0x70, 0x86),
        tab_active_bg: rgb(0x89, 0xb4, 0xfa),
        tab_active_fg: rgb(0x1e, 0x1e, 0x2e),
        tab_modified_fg: rgb(0xfa, 0xb3, 0x87),
        whitespace: rgb(0x6c, 0x70, 0x86),
        indent_guide: rgb(0x31, 0x32, 0x44),
        error: rgb(0xf3, 0x8b, 0xa8),
        warning: rgb(0xf9, 0xe2, 0xaf),
        info: rgb(0x89, 0xdd, 0xeb),
        hint: rgb(0xa6, 0xe3, 0xa1),
    }
}

fn catppuccin_latte() -> Theme {
    Theme {
        name: "catppuccin-latte".into(),
        bg: rgb(0xef, 0xf1, 0xf5),
        fg: rgb(0x4c, 0x4f, 0x69),
        current_line_bg: rgb(0xdc, 0xe0, 0xe8),
        gutter_bg: rgb(0xef, 0xf1, 0xf5),
        gutter_fg: rgb(0x9c, 0xa0, 0xb0),
        gutter_active_fg: rgb(0x4c, 0x4f, 0x69),
        keyword: rgb(0x88, 0x39, 0xef),
        type_: rgb(0x1e, 0x66, 0xf5),
        number: rgb(0xfe, 0x64, 0x0b),
        string: rgb(0x40, 0xa0, 0x2b),
        comment: rgb(0x9c, 0xa0, 0xb0),
        operator: rgb(0x04, 0xa5, 0xe5),
        function: rgb(0x1e, 0x66, 0xf5),
        constant: rgb(0xfe, 0x64, 0x0b),
        punctuation: rgb(0x6c, 0x6f, 0x85),
        selection_bg: rgb(0xac, 0xb0, 0xbe),
        selection_fg: rgb(0x4c, 0x4f, 0x69),
        block_selection_bg: rgb(0xbc, 0xc0, 0xcc),
        block_selection_fg: rgb(0x4c, 0x4f, 0x69),
        bracket_match_bg: rgb(0xea, 0x76, 0xcb),
        bracket_match_fg: rgb(0xef, 0xf1, 0xf5),
        cursor_fg: rgb(0xef, 0xf1, 0xf5),
        cursor_bg: rgb(0xdc, 0x8a, 0x78),
        status_normal_bg: rgb(0xdc, 0xe0, 0xe8),
        status_normal_fg: rgb(0x4c, 0x4f, 0x69),
        status_visual_bg: rgb(0x88, 0x39, 0xef),
        status_visual_fg: rgb(0xef, 0xf1, 0xf5),
        status_search_bg: rgb(0xdf, 0x8e, 0x1d),
        status_search_fg: rgb(0xef, 0xf1, 0xf5),
        status_command_bg: rgb(0x40, 0xa0, 0x2b),
        status_command_fg: rgb(0xef, 0xf1, 0xf5),
        status_menu_bg: rgb(0xdc, 0xe0, 0xe8),
        status_menu_fg: rgb(0x4c, 0x4f, 0x69),
        message_bg: rgb(0xdc, 0xe0, 0xe8),
        message_fg: rgb(0x4c, 0x4f, 0x69),
        menu_bg: rgb(0xdc, 0xe0, 0xe8),
        menu_fg: rgb(0x4c, 0x4f, 0x69),
        menu_selected_bg: rgb(0x1e, 0x66, 0xf5),
        menu_selected_fg: rgb(0xef, 0xf1, 0xf5),
        menu_border: rgb(0x9c, 0xa0, 0xb0),
        search_bg: rgb(0xdf, 0x8e, 0x1d),
        search_fg: rgb(0xef, 0xf1, 0xf5),
        search_current_bg: rgb(0xfe, 0x64, 0x0b),
        search_current_fg: rgb(0xef, 0xf1, 0xf5),
        tab_bar_bg: rgb(0xdc, 0xe0, 0xe8),
        tab_bar_fg: rgb(0x9c, 0xa0, 0xb0),
        tab_active_bg: rgb(0x1e, 0x66, 0xf5),
        tab_active_fg: rgb(0xef, 0xf1, 0xf5),
        tab_modified_fg: rgb(0xdf, 0x8e, 0x1d),
        whitespace: rgb(0x9c, 0xa0, 0xb0),
        indent_guide: rgb(0xdc, 0xe0, 0xe8),
        error: rgb(0xd2, 0x0f, 0x39),
        warning: rgb(0xdf, 0x8e, 0x1d),
        info: rgb(0x04, 0xa5, 0xe5),
        hint: rgb(0x40, 0xa0, 0x2b),
    }
}

fn rose_pine() -> Theme {
    Theme {
        name: "rose-pine".into(),
        bg: rgb(0x19, 0x17, 0x24),
        fg: rgb(0xe0, 0xde, 0xf4),
        current_line_bg: rgb(0x26, 0x23, 0x3a),
        gutter_bg: rgb(0x19, 0x17, 0x24),
        gutter_fg: rgb(0x6e, 0x6a, 0x86),
        gutter_active_fg: rgb(0xe0, 0xde, 0xf4),
        keyword: rgb(0x31, 0x74, 0x8f),
        type_: rgb(0x9c, 0xcf, 0xd8),
        number: rgb(0xeb, 0xbc, 0xba),
        string: rgb(0xf6, 0xc1, 0x77),
        comment: rgb(0x6e, 0x6a, 0x86),
        operator: rgb(0xeb, 0xbc, 0xba),
        function: rgb(0xea, 0x9a, 0x97),
        constant: rgb(0xc4, 0xa7, 0xe7),
        punctuation: rgb(0x90, 0x86, 0xaa),
        selection_bg: rgb(0x40, 0x3d, 0x52),
        selection_fg: rgb(0xe0, 0xde, 0xf4),
        block_selection_bg: rgb(0x52, 0x4f, 0x67),
        block_selection_fg: rgb(0xe0, 0xde, 0xf4),
        bracket_match_bg: rgb(0xea, 0x9a, 0x97),
        bracket_match_fg: rgb(0x19, 0x17, 0x24),
        cursor_fg: rgb(0x19, 0x17, 0x24),
        cursor_bg: rgb(0xe0, 0xde, 0xf4),
        status_normal_bg: rgb(0x26, 0x23, 0x3a),
        status_normal_fg: rgb(0xe0, 0xde, 0xf4),
        status_visual_bg: rgb(0xc4, 0xa7, 0xe7),
        status_visual_fg: rgb(0x19, 0x17, 0x24),
        status_search_bg: rgb(0xf6, 0xc1, 0x77),
        status_search_fg: rgb(0x19, 0x17, 0x24),
        status_command_bg: rgb(0x31, 0x74, 0x8f),
        status_command_fg: rgb(0xe0, 0xde, 0xf4),
        status_menu_bg: rgb(0x26, 0x23, 0x3a),
        status_menu_fg: rgb(0xe0, 0xde, 0xf4),
        message_bg: rgb(0x26, 0x23, 0x3a),
        message_fg: rgb(0xe0, 0xde, 0xf4),
        menu_bg: rgb(0x26, 0x23, 0x3a),
        menu_fg: rgb(0xe0, 0xde, 0xf4),
        menu_selected_bg: rgb(0xea, 0x9a, 0x97),
        menu_selected_fg: rgb(0x19, 0x17, 0x24),
        menu_border: rgb(0x6e, 0x6a, 0x86),
        search_bg: rgb(0xf6, 0xc1, 0x77),
        search_fg: rgb(0x19, 0x17, 0x24),
        search_current_bg: rgb(0xeb, 0xbc, 0xba),
        search_current_fg: rgb(0x19, 0x17, 0x24),
        tab_bar_bg: rgb(0x26, 0x23, 0x3a),
        tab_bar_fg: rgb(0x6e, 0x6a, 0x86),
        tab_active_bg: rgb(0xea, 0x9a, 0x97),
        tab_active_fg: rgb(0x19, 0x17, 0x24),
        tab_modified_fg: rgb(0xf6, 0xc1, 0x77),
        whitespace: rgb(0x6e, 0x6a, 0x86),
        indent_guide: rgb(0x26, 0x23, 0x3a),
        error: rgb(0xeb, 0x6f, 0x92),
        warning: rgb(0xf6, 0xc1, 0x77),
        info: rgb(0x9c, 0xcf, 0xd8),
        hint: rgb(0x31, 0x74, 0x8f),
    }
}

fn everforest() -> Theme {
    Theme {
        name: "everforest".into(),
        bg: rgb(0x2d, 0x35, 0x39),
        fg: rgb(0xd3, 0xc6, 0xaa),
        current_line_bg: rgb(0x34, 0x3f, 0x44),
        gutter_bg: rgb(0x2d, 0x35, 0x39),
        gutter_fg: rgb(0x7a, 0x84, 0x7c),
        gutter_active_fg: rgb(0xd3, 0xc6, 0xaa),
        keyword: rgb(0xe6, 0x7e, 0x80),
        type_: rgb(0x83, 0xc0, 0x92),
        number: rgb(0xd6, 0x99, 0xb6),
        string: rgb(0xa7, 0xc0, 0x80),
        comment: rgb(0x85, 0x92, 0x89),
        operator: rgb(0xe6, 0x98, 0x75),
        function: rgb(0x7f, 0xbb, 0xb3),
        constant: rgb(0xd6, 0x99, 0xb6),
        punctuation: rgb(0xd3, 0xc6, 0xaa),
        selection_bg: rgb(0x4a, 0x55, 0x58),
        selection_fg: rgb(0xd3, 0xc6, 0xaa),
        block_selection_bg: rgb(0x60, 0x6c, 0x6a),
        block_selection_fg: rgb(0xd3, 0xc6, 0xaa),
        bracket_match_bg: rgb(0xa7, 0xc0, 0x80),
        bracket_match_fg: rgb(0x2d, 0x35, 0x39),
        cursor_fg: rgb(0x2d, 0x35, 0x39),
        cursor_bg: rgb(0xd3, 0xc6, 0xaa),
        status_normal_bg: rgb(0x34, 0x3f, 0x44),
        status_normal_fg: rgb(0xd3, 0xc6, 0xaa),
        status_visual_bg: rgb(0xe6, 0x7e, 0x80),
        status_visual_fg: rgb(0x2d, 0x35, 0x39),
        status_search_bg: rgb(0xe6, 0x98, 0x75),
        status_search_fg: rgb(0x2d, 0x35, 0x39),
        status_command_bg: rgb(0x83, 0xc0, 0x92),
        status_command_fg: rgb(0x2d, 0x35, 0x39),
        status_menu_bg: rgb(0x34, 0x3f, 0x44),
        status_menu_fg: rgb(0xd3, 0xc6, 0xaa),
        message_bg: rgb(0x34, 0x3f, 0x44),
        message_fg: rgb(0xd3, 0xc6, 0xaa),
        menu_bg: rgb(0x34, 0x3f, 0x44),
        menu_fg: rgb(0xd3, 0xc6, 0xaa),
        menu_selected_bg: rgb(0x7f, 0xbb, 0xb3),
        menu_selected_fg: rgb(0x2d, 0x35, 0x39),
        menu_border: rgb(0x7a, 0x84, 0x7c),
        search_bg: rgb(0xe6, 0x98, 0x75),
        search_fg: rgb(0x2d, 0x35, 0x39),
        search_current_bg: rgb(0xd6, 0x99, 0xb6),
        search_current_fg: rgb(0x2d, 0x35, 0x39),
        tab_bar_bg: rgb(0x34, 0x3f, 0x44),
        tab_bar_fg: rgb(0x7a, 0x84, 0x7c),
        tab_active_bg: rgb(0x7f, 0xbb, 0xb3),
        tab_active_fg: rgb(0x2d, 0x35, 0x39),
        tab_modified_fg: rgb(0xe6, 0x98, 0x75),
        whitespace: rgb(0x7a, 0x84, 0x7c),
        indent_guide: rgb(0x34, 0x3f, 0x44),
        error: rgb(0xe6, 0x7e, 0x80),
        warning: rgb(0xe6, 0x98, 0x75),
        info: rgb(0x7f, 0xbb, 0xb3),
        hint: rgb(0xa7, 0xc0, 0x80),
    }
}

fn ayu_dark() -> Theme {
    Theme {
        name: "ayu-dark".into(),
        bg: rgb(0x0a, 0x0e, 0x14),
        fg: rgb(0xbf, 0xb6, 0xdb),
        current_line_bg: rgb(0x13, 0x17, 0x21),
        gutter_bg: rgb(0x0a, 0x0e, 0x14),
        gutter_fg: rgb(0x3f, 0x44, 0x4d),
        gutter_active_fg: rgb(0xbf, 0xb6, 0xdb),
        keyword: rgb(0xff, 0x8f, 0x40),
        type_: rgb(0xff, 0xee, 0x99),
        number: rgb(0xd2, 0xa6, 0xff),
        string: rgb(0xa6, 0xdc, 0x76),
        comment: rgb(0x5c, 0x67, 0x76),
        operator: rgb(0xf2, 0x96, 0x5f),
        function: rgb(0xff, 0xbc, 0x51),
        constant: rgb(0xd2, 0xa6, 0xff),
        punctuation: rgb(0xbf, 0xb6, 0xdb),
        selection_bg: rgb(0x25, 0x30, 0x40),
        selection_fg: rgb(0xbf, 0xb6, 0xdb),
        block_selection_bg: rgb(0x33, 0x40, 0x55),
        block_selection_fg: rgb(0xbf, 0xb6, 0xdb),
        bracket_match_bg: rgb(0xff, 0x8f, 0x40),
        bracket_match_fg: rgb(0x0a, 0x0e, 0x14),
        cursor_fg: rgb(0x0a, 0x0e, 0x14),
        cursor_bg: rgb(0xff, 0xbc, 0x51),
        status_normal_bg: rgb(0x13, 0x17, 0x21),
        status_normal_fg: rgb(0xbf, 0xb6, 0xdb),
        status_visual_bg: rgb(0xff, 0x8f, 0x40),
        status_visual_fg: rgb(0x0a, 0x0e, 0x14),
        status_search_bg: rgb(0xff, 0xee, 0x99),
        status_search_fg: rgb(0x0a, 0x0e, 0x14),
        status_command_bg: rgb(0xa6, 0xdc, 0x76),
        status_command_fg: rgb(0x0a, 0x0e, 0x14),
        status_menu_bg: rgb(0x13, 0x17, 0x21),
        status_menu_fg: rgb(0xbf, 0xb6, 0xdb),
        message_bg: rgb(0x13, 0x17, 0x21),
        message_fg: rgb(0xbf, 0xb6, 0xdb),
        menu_bg: rgb(0x13, 0x17, 0x21),
        menu_fg: rgb(0xbf, 0xb6, 0xdb),
        menu_selected_bg: rgb(0xff, 0xbc, 0x51),
        menu_selected_fg: rgb(0x0a, 0x0e, 0x14),
        menu_border: rgb(0x5c, 0x67, 0x76),
        search_bg: rgb(0xff, 0xee, 0x99),
        search_fg: rgb(0x0a, 0x0e, 0x14),
        search_current_bg: rgb(0xff, 0x8f, 0x40),
        search_current_fg: rgb(0x0a, 0x0e, 0x14),
        tab_bar_bg: rgb(0x13, 0x17, 0x21),
        tab_bar_fg: rgb(0x5c, 0x67, 0x76),
        tab_active_bg: rgb(0xff, 0xbc, 0x51),
        tab_active_fg: rgb(0x0a, 0x0e, 0x14),
        tab_modified_fg: rgb(0xff, 0x8f, 0x40),
        whitespace: rgb(0x3f, 0x44, 0x4d),
        indent_guide: rgb(0x13, 0x17, 0x21),
        error: rgb(0xf0, 0x71, 0x78),
        warning: rgb(0xff, 0xee, 0x99),
        info: rgb(0x59, 0xc2, 0xff),
        hint: rgb(0x95, 0xe6, 0xa2),
    }
}

fn kanagawa() -> Theme {
    Theme {
        name: "kanagawa".into(),
        bg: rgb(0x1f, 0x1f, 0x28),
        fg: rgb(0xdc, 0xd7, 0xba),
        current_line_bg: rgb(0x2a, 0x2a, 0x37),
        gutter_bg: rgb(0x1f, 0x1f, 0x28),
        gutter_fg: rgb(0x54, 0x54, 0x6d),
        gutter_active_fg: rgb(0xdc, 0xd7, 0xba),
        keyword: rgb(0x95, 0x7f, 0xb8),
        type_: rgb(0x7e, 0x9c, 0xf0),
        number: rgb(0xd2, 0x7e, 0x99),
        string: rgb(0x98, 0xbb, 0x6c),
        comment: rgb(0x72, 0x71, 0x69),
        operator: rgb(0xff, 0xa0, 0x66),
        function: rgb(0x7e, 0x9c, 0xf0),
        constant: rgb(0xff, 0xa0, 0x66),
        punctuation: rgb(0xdc, 0xd7, 0xba),
        selection_bg: rgb(0x2d, 0x4f, 0x67),
        selection_fg: rgb(0xdc, 0xd7, 0xba),
        block_selection_bg: rgb(0x54, 0x54, 0x6d),
        block_selection_fg: rgb(0xdc, 0xd7, 0xba),
        bracket_match_bg: rgb(0xff, 0xa0, 0x66),
        bracket_match_fg: rgb(0x1f, 0x1f, 0x28),
        cursor_fg: rgb(0x1f, 0x1f, 0x28),
        cursor_bg: rgb(0xc8, 0xc0, 0x93),
        status_normal_bg: rgb(0x2a, 0x2a, 0x37),
        status_normal_fg: rgb(0xdc, 0xd7, 0xba),
        status_visual_bg: rgb(0x95, 0x7f, 0xb8),
        status_visual_fg: rgb(0x1f, 0x1f, 0x28),
        status_search_bg: rgb(0xff, 0xa0, 0x66),
        status_search_fg: rgb(0x1f, 0x1f, 0x28),
        status_command_bg: rgb(0x98, 0xbb, 0x6c),
        status_command_fg: rgb(0x1f, 0x1f, 0x28),
        status_menu_bg: rgb(0x2a, 0x2a, 0x37),
        status_menu_fg: rgb(0xdc, 0xd7, 0xba),
        message_bg: rgb(0x2a, 0x2a, 0x37),
        message_fg: rgb(0xdc, 0xd7, 0xba),
        menu_bg: rgb(0x2a, 0x2a, 0x37),
        menu_fg: rgb(0xdc, 0xd7, 0xba),
        menu_selected_bg: rgb(0x7e, 0x9c, 0xf0),
        menu_selected_fg: rgb(0x1f, 0x1f, 0x28),
        menu_border: rgb(0x54, 0x54, 0x6d),
        search_bg: rgb(0xff, 0xa0, 0x66),
        search_fg: rgb(0x1f, 0x1f, 0x28),
        search_current_bg: rgb(0xc0, 0xa3, 0x6e),
        search_current_fg: rgb(0x1f, 0x1f, 0x28),
        tab_bar_bg: rgb(0x2a, 0x2a, 0x37),
        tab_bar_fg: rgb(0x54, 0x54, 0x6d),
        tab_active_bg: rgb(0x7e, 0x9c, 0xf0),
        tab_active_fg: rgb(0x1f, 0x1f, 0x28),
        tab_modified_fg: rgb(0xff, 0xa0, 0x66),
        whitespace: rgb(0x54, 0x54, 0x6d),
        indent_guide: rgb(0x2a, 0x2a, 0x37),
        error: rgb(0xe4, 0x6b, 0x75),
        warning: rgb(0xff, 0xa0, 0x66),
        info: rgb(0x7e, 0x9c, 0xf0),
        hint: rgb(0x98, 0xbb, 0x6c),
    }
}

fn builtin_theme(name: &str) -> Option<Theme> {
    match name {
        "default" => Some(default_theme()),
        "solarized-dark" => Some(solarized_dark()),
        "solarized-light" => Some(solarized_light()),
        "monokai" => Some(monokai()),
        "dracula" => Some(dracula()),
        "nord" => Some(nord()),
        "gruvbox" => Some(gruvbox()),
        "one-dark" => Some(one_dark()),
        "tokyo-night" => Some(tokyo_night()),
        "tokyo-night-storm" => Some(tokyo_night_storm()),
        "catppuccin-mocha" => Some(catppuccin_mocha()),
        "catppuccin-latte" => Some(catppuccin_latte()),
        "rose-pine" => Some(rose_pine()),
        "everforest" => Some(everforest()),
        "ayu-dark" => Some(ayu_dark()),
        "kanagawa" => Some(kanagawa()),
        _ => None,
    }
}

pub fn list_all() -> Vec<String> {
    let mut names: Vec<String> = builtin_names().iter().map(|s| (*s).to_string()).collect();
    for dir in platform::theme_dirs() {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.extension().and_then(|s| s.to_str()) != Some("json") {
                    continue;
                }
                if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                    let s = stem.to_string();
                    if !names.contains(&s) {
                        names.push(s);
                    }
                }
            }
        }
    }
    names.sort();
    names
}

fn find_user_theme_path(name: &str) -> Option<PathBuf> {
    for dir in platform::theme_dirs() {
        let p = dir.join(format!("{}.json", name));
        if p.exists() {
            return Some(p);
        }
    }
    None
}

pub fn load(name: &str) -> Theme {
    if name.is_empty() {
        return default_theme();
    }
    if let Some(builtin) = builtin_theme(name) {
        if let Some(path) = find_user_theme_path(name) {
            if let Ok(s) = std::fs::read_to_string(&path) {
                if let Ok(user_t) = Theme::from_json_with_base(&s, &builtin, Some(name)) {
                    return user_t;
                }
            }
        }
        return builtin;
    }
    if let Some(path) = find_user_theme_path(name) {
        if let Ok(s) = std::fs::read_to_string(&path) {
            match Theme::from_json(&s, Some(name)) {
                Ok(t) => return t,
                Err(_) => return default_theme(),
            }
        }
    }
    default_theme()
}

pub fn user_theme_path(name: &str) -> PathBuf {
    platform::config_dir()
        .join("themes")
        .join(format!("{}.json", name))
}

pub fn save_user_theme(theme: &Theme, name: &str) -> Result<PathBuf> {
    let path = user_theme_path(name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut copy = theme.clone();
    copy.name = name.to_string();
    let json = copy.to_json()?;
    std::fs::write(&path, json)?;
    Ok(path)
}

pub fn remove_user_theme(name: &str) -> Result<bool> {
    let mut removed = false;
    for dir in platform::theme_dirs() {
        let p = dir.join(format!("{}.json", name));
        if p.exists() && std::fs::remove_file(&p).is_ok() {
            removed = true;
        }
    }
    if !removed && builtin_names().contains(&name) {
        return Err(Error::Message(format!(
            "cannot delete built-in theme '{}'",
            name
        )));
    }
    Ok(removed)
}

pub fn is_builtin(name: &str) -> bool {
    builtin_names().contains(&name)
}
