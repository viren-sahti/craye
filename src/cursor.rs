#[derive(Clone, Debug, Default)]
pub struct Cursor {
    pub cx: usize,
    pub cy: usize,
    pub rx: usize,
    pub rowoff: usize,
    pub coloff: usize,
    pub preferred_col: Option<usize>,
}

impl Cursor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn position(&self) -> (usize, usize) {
        (self.cx, self.cy)
    }

    pub fn set_position(&mut self, cx: usize, cy: usize) {
        self.cx = cx;
        self.cy = cy;
    }

    pub fn clamp(&mut self, num_lines: usize, line_len: usize) {
        if num_lines == 0 {
            self.cx = 0;
            self.cy = 0;
            return;
        }
        if self.cy >= num_lines {
            self.cy = num_lines - 1;
        }
        if self.cx > line_len {
            self.cx = line_len;
        }
    }

    pub fn reset(&mut self) {
        self.cx = 0;
        self.cy = 0;
        self.rx = 0;
        self.rowoff = 0;
        self.coloff = 0;
        self.preferred_col = None;
    }
}
