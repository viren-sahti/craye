use regex::{Regex, RegexBuilder};

use crate::buffer::Buffer;
use crate::error::{Error, Result};

pub struct Search {
    pattern: Option<String>,
    regex: Option<Regex>,
    case_sensitive: bool,
    smart_case: bool,
    current: Option<(usize, usize, usize)>,
    current_version: Option<u64>,
}

impl Search {
    pub fn new() -> Self {
        Self {
            pattern: None,
            regex: None,
            case_sensitive: false,
            smart_case: true,
            current: None,
            current_version: None,
        }
    }

    pub fn set_pattern(
        &mut self,
        pattern: &str,
        case_sensitive: bool,
        smart_case: bool,
    ) -> Result<()> {
        self.case_sensitive = case_sensitive;
        self.smart_case = smart_case;
        if pattern.is_empty() {
            self.pattern = None;
            self.regex = None;
            self.current = None;
            self.current_version = None;
            return Ok(());
        }
        let effective_case = if case_sensitive {
            true
        } else if smart_case {
            pattern.chars().any(|c| c.is_uppercase())
        } else {
            false
        };
        let re = RegexBuilder::new(pattern)
            .case_insensitive(!effective_case)
            .multi_line(false)
            .build()
            .map_err(|e| Error::Message(format!("invalid regex: {}", e)))?;
        self.pattern = Some(pattern.to_string());
        self.regex = Some(re);
        self.current = None;
        self.current_version = None;
        Ok(())
    }

    pub fn clear(&mut self) {
        self.pattern = None;
        self.regex = None;
        self.current = None;
        self.current_version = None;
    }

    pub fn is_active(&self) -> bool {
        self.regex.is_some()
    }

    pub fn pattern(&self) -> Option<&str> {
        self.pattern.as_deref()
    }

    pub fn current(&self) -> Option<(usize, usize, usize)> {
        self.current
    }

    pub fn current_version(&self) -> Option<u64> {
        self.current_version
    }

    pub fn valid_current(&self, buffer_version: u64) -> Option<(usize, usize, usize)> {
        match self.current_version {
            Some(v) if v != buffer_version => None,
            _ => self.current,
        }
    }

    pub fn set_current(&mut self, line: usize, start: usize, end: usize) {
        self.current = Some((line, start, end));
    }

    pub fn invalidate_current(&mut self) {
        self.current = None;
        self.current_version = None;
    }

    fn record_current(&mut self, line: usize, start: usize, end: usize, version: u64) {
        self.current = Some((line, start, end));
        self.current_version = Some(version);
    }

    pub fn matches_in_line(&self, line: &str) -> Vec<(usize, usize)> {
        let Some(re) = &self.regex else {
            return Vec::new();
        };
        re.find_iter(line)
            .filter(|m| m.start() < m.end())
            .map(|m| (m.start(), m.end()))
            .collect()
    }

    pub fn find_next(
        &mut self,
        buffer: &Buffer,
        cx: usize,
        cy: usize,
    ) -> Option<(usize, usize)> {
        let re = self.regex.as_ref()?.clone();
        let num_lines = buffer.num_lines();
        if num_lines == 0 {
            return None;
        }
        let cy = cy.min(num_lines - 1);
        let version = buffer.version;

        if let Some(line) = buffer.line(cy) {
            let start = (cx + 1).min(line.len());
            if start <= line.len() {
                for m in re.find_iter(&line[start..]) {
                    if m.start() < m.end() {
                        let s = start + m.start();
                        let e = start + m.end();
                        self.record_current(cy, s, e, version);
                        return Some((s, cy));
                    }
                }
            }
        }

        for y in (cy + 1)..num_lines {
            if let Some(line) = buffer.line(y) {
                for m in re.find_iter(line) {
                    if m.start() < m.end() {
                        self.record_current(y, m.start(), m.end(), version);
                        return Some((m.start(), y));
                    }
                }
            }
        }
        None
    }

    pub fn find_prev(
        &mut self,
        buffer: &Buffer,
        cx: usize,
        cy: usize,
    ) -> Option<(usize, usize)> {
        let re = self.regex.as_ref()?.clone();
        let num_lines = buffer.num_lines();
        if num_lines == 0 {
            return None;
        }
        let cy = cy.min(num_lines - 1);
        let version = buffer.version;

        if let Some(line) = buffer.line(cy) {
            let end = cx.min(line.len());
            if end > 0 {
                let mut last: Option<(usize, usize)> = None;
                for m in re.find_iter(&line[..end]) {
                    if m.start() < m.end() && m.end() <= end {
                        last = Some((m.start(), m.end()));
                    }
                }
                if let Some((s, e)) = last {
                    self.record_current(cy, s, e, version);
                    return Some((s, cy));
                }
            }
        }

        for y in (0..cy).rev() {
            if let Some(line) = buffer.line(y) {
                let mut last: Option<(usize, usize)> = None;
                for m in re.find_iter(line) {
                    if m.start() < m.end() {
                        last = Some((m.start(), m.end()));
                    }
                }
                if let Some((s, e)) = last {
                    self.record_current(y, s, e, version);
                    return Some((s, y));
                }
            }
        }
        None
    }

    pub fn find_first(&mut self, buffer: &Buffer) -> Option<(usize, usize)> {
        let re = self.regex.as_ref()?.clone();
        let version = buffer.version;
        for y in 0..buffer.num_lines() {
            if let Some(line) = buffer.line(y) {
                for m in re.find_iter(line) {
                    if m.start() < m.end() {
                        self.record_current(y, m.start(), m.end(), version);
                        return Some((m.start(), y));
                    }
                }
            }
        }
        None
    }

    pub fn find_last(&mut self, buffer: &Buffer) -> Option<(usize, usize)> {
        let re = self.regex.as_ref()?.clone();
        let num = buffer.num_lines();
        if num == 0 {
            return None;
        }
        let version = buffer.version;
        for y in (0..num).rev() {
            if let Some(line) = buffer.line(y) {
                let mut last: Option<(usize, usize)> = None;
                for m in re.find_iter(line) {
                    if m.start() < m.end() {
                        last = Some((m.start(), m.end()));
                    }
                }
                if let Some((s, e)) = last {
                    self.record_current(y, s, e, version);
                    return Some((s, y));
                }
            }
        }
        None
    }

    pub fn find_next_wrap(
        &mut self,
        buffer: &Buffer,
        cx: usize,
        cy: usize,
    ) -> Option<(usize, usize)> {
        if let Some(pos) = self.find_next(buffer, cx, cy) {
            return Some(pos);
        }
        self.find_first(buffer)
    }

    pub fn find_next_wrap_inclusive(
        &mut self,
        buffer: &Buffer,
        cx: usize,
        cy: usize,
    ) -> Option<(usize, usize)> {
        let re = self.regex.as_ref()?.clone();
        let num_lines = buffer.num_lines();
        if num_lines == 0 {
            return None;
        }
        let cy = cy.min(num_lines - 1);
        let version = buffer.version;

        if let Some(line) = buffer.line(cy) {
            let start = cx.min(line.len());
            for m in re.find_iter(&line[start..]) {
                if m.start() < m.end() {
                    let s = start + m.start();
                    let e = start + m.end();
                    self.record_current(cy, s, e, version);
                    return Some((s, cy));
                }
            }
        }

        for y in (cy + 1)..num_lines {
            if let Some(line) = buffer.line(y) {
                for m in re.find_iter(line) {
                    if m.start() < m.end() {
                        self.record_current(y, m.start(), m.end(), version);
                        return Some((m.start(), y));
                    }
                }
            }
        }

        self.find_first(buffer)
    }

    pub fn find_prev_wrap(
        &mut self,
        buffer: &Buffer,
        cx: usize,
        cy: usize,
    ) -> Option<(usize, usize)> {
        if let Some(pos) = self.find_prev(buffer, cx, cy) {
            return Some(pos);
        }
        self.find_last(buffer)
    }

    pub fn match_count(&self, buffer: &Buffer) -> usize {
        let Some(re) = &self.regex else {
            return 0;
        };
        let mut count = 0;
        for line in &buffer.lines {
            for m in re.find_iter(line) {
                if m.start() < m.end() {
                    count += 1;
                }
            }
        }
        count
    }
}

impl Default for Search {
    fn default() -> Self {
        Self::new()
    }
}