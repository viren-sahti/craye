#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Insert,
    Visual,
    VisualBlock,
    Search,
    Command,
    Menu,
    Input,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Mode::Normal => "NORMAL",
            Mode::Insert => "INSERT",
            Mode::Visual => "VISUAL",
            Mode::VisualBlock => "V-BLOCK",
            Mode::Search => "SEARCH",
            Mode::Command => "COMMAND",
            Mode::Menu => "MENU",
            Mode::Input => "INPUT",
        }
    }

    pub fn is_visual(self) -> bool {
        matches!(self, Mode::Visual | Mode::VisualBlock)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MenuKind {
    None,
    Theme,
    Buffer,
    FileFinder,
    Recent,
    Marks,
    Help,
}
