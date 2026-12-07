// text.rs: port of text.js, string tools (measure, wrap, align, truncate)

pub struct Size {
    pub width: usize,
    pub height: usize,
}

pub fn measure(s: &str) -> Size {
    let lines: Vec<&str> = s.split('\n').collect();
    let width = lines.iter().map(|l| length(l)).max().unwrap_or(0);
    Size { width, height: lines.len() }
}

// In code points: '█', '╳' or an emoji count as one cell
pub fn length(s: &str) -> usize {
    s.chars().count()
}

// Wraps to width, at spaces; words longer than width are kept whole
pub fn wrap(s: &str, width: usize) -> String {
    let mut out: Vec<String> = vec![];
    for p in s.split('\n') {
        let mut line = String::new();
        let mut len = 0;
        for word in p.split(' ') {
            let wl = length(word);
            if len == 0 {
                line = word.to_string();
                len = wl;
            } else if len + 1 + wl <= width {
                line.push(' ');
                line.push_str(word);
                len += 1 + wl;
            } else {
                out.push(std::mem::take(&mut line));
                line = word.to_string();
                len = wl;
            }
        }
        out.push(line);
    }
    out.join("\n")
}

// Pads a line to width (left aligned, the mode infoText() uses)
pub fn align(s: &str, width: usize) -> String {
    let n = length(s);
    if n >= width {
        return s.to_string();
    }
    format!("{s}{}", " ".repeat(width - n))
}

pub fn truncate(s: &str, width: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= width {
        return s.to_string();
    }
    let mut t: String = chars[..width.saturating_sub(1)].iter().collect();
    t.push('…');
    t
}
