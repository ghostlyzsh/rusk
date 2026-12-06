use std::borrow::Cow;

pub mod error;

#[derive(Debug, Clone)]
pub struct SourceFile {
    pub src: String,
    pub lines: Vec<u32>,
}

impl SourceFile {
    pub fn new(src: String) -> Self {
        let mut lines = vec![0];
        let mut src_iter = src.chars();
        while let Some(i) = src_iter.position(|c| c == '\n') {
            lines.push(lines.last().unwrap_or(&0) + i as u32 + 1);
            // unwrap is safe because we just pushed to the vec
            if *lines.last().unwrap() > src.len() as u32 {
                lines.pop();
                break;
            }
        }

        Self {
            src,
            lines,
        }
    }

    pub fn get_char(&self, position: usize) -> Option<char> {
        self.src.chars().nth(position)
    }
    pub fn get_slice(&self, start: usize, len: usize) -> Option<&str> {
        self.src.get(start..start+len)
    }

    /// returns (line number, line start position)
    pub fn get_line_number_pos(&self, position: usize) -> (usize, usize) {
        let (mut line_number, mut line_start) = (0, 0);
        for (i, &start) in self.lines.iter().enumerate() {
            if position < start as usize {
                break;
            }
            line_number = i;
            line_start = start;
        }
        (line_number, line_start as usize)
    }
    pub fn get_line(&self, line_number: usize) -> Option<Cow<'_, str>> {
        if line_number > self.lines.len() {
            return None;
        }
        let start = self.lines[line_number] as usize;
        let end = if line_number+1 < self.lines.len() {
            self.lines[line_number+1] as usize - 1
        } else {
            self.src.len()
        };
        Some(Cow::from(&self.src[start..end]))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}
impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
    pub fn zero() -> Self {
        Self { start: 0, end: 0 }
    }
    pub fn at(position: usize) -> Self {
        Self { start: position, end: position+1 }
    }

    pub fn len(&self) -> usize {
        self.end - self.start
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get_slice<'a>(&self, source_file: &'a SourceFile) -> Option<&'a str> {
        source_file.get_slice(self.start, self.end - self.start)
    }
}