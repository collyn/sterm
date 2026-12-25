//! Lệnh theo dòng của editor file, giống VS Code: dời dòng, nhân đôi dòng, xoá dòng, chèn dòng,
//! chọn dòng, chọn lần xuất hiện kế tiếp.
//!
//! Mọi hàm ở đây thuần tuý: nhận text và vùng chọn theo chỉ số ký tự (bắt đầu từ 0) và trả về một
//! lần thay thế liền khối cùng vùng chọn mới. Phần gắn vào buffer nằm ở `model.rs`.

use std::ops::Range;

/// Vùng chọn theo chỉ số ký tự. `head` là đầu con trỏ, `tail` là đầu neo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sel {
    pub head: usize,
    pub tail: usize,
}

impl Sel {
    pub fn cursor(at: usize) -> Self {
        Self { head: at, tail: at }
    }

    fn start(&self) -> usize {
        self.head.min(self.tail)
    }

    fn end(&self) -> usize {
        self.head.max(self.tail)
    }

    fn is_empty(&self) -> bool {
        self.head == self.tail
    }
}

/// Một lần thay `range` bằng `text`, kèm vùng chọn sau khi thay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineEdit {
    pub range: Range<usize>,
    pub text: String,
    pub selections: Vec<Sel>,
}

/// Chỉ số ký tự bắt đầu của từng dòng. Luôn có ít nhất một dòng.
fn line_starts(chars: &[char]) -> Vec<usize> {
    let mut starts = vec![0];
    for (i, c) in chars.iter().enumerate() {
        if *c == '\n' {
            starts.push(i + 1);
        }
    }
    starts
}

fn line_of(starts: &[usize], offset: usize) -> usize {
    starts.partition_point(|s| *s <= offset).saturating_sub(1)
}

/// Dải dòng (gồm cả hai đầu) mà các vùng chọn chạm tới. Vùng chọn không rỗng kết thúc ở cột 0 của
/// một dòng thì không tính dòng đó, như VS Code.
fn selected_line_span(starts: &[usize], sels: &[Sel]) -> (usize, usize) {
    let first = sels
        .iter()
        .map(|s| line_of(starts, s.start()))
        .min()
        .unwrap_or(0);
    let last = sels
        .iter()
        .map(|s| {
            let line = line_of(starts, s.end());
            if !s.is_empty() && starts[line] == s.end() && line > first {
                line - 1
            } else {
                line
            }
        })
        .max()
        .unwrap_or(0);
    (first, last.max(first))
}

/// Vị trí kết thúc của dòng `line` không tính ký tự xuống dòng.
fn line_end(chars: &[char], starts: &[usize], line: usize) -> usize {
    match starts.get(line + 1) {
        Some(next) => next - 1,
        None => chars.len(),
    }
}

fn collect(chars: &[char], range: Range<usize>) -> String {
    chars[range].iter().collect()
}

fn shift(sel: Sel, delta: isize) -> Sel {
    let apply = |v: usize| (v as isize + delta).max(0) as usize;
    Sel {
        head: apply(sel.head),
        tail: apply(sel.tail),
    }
}

/// Alt+Lên / Alt+Xuống: dời các dòng đang chọn một dòng.
pub fn move_lines(text: &str, sels: &[Sel], down: bool) -> Option<LineEdit> {
    let chars: Vec<char> = text.chars().collect();
    let starts = line_starts(&chars);
    let (first, last) = selected_line_span(&starts, sels);
    let line_count = starts.len();
    let block_start = starts[first];
    let block_end = line_end(&chars, &starts, last);

    if down {
        if last + 1 >= line_count {
            return None;
        }
        let other_start = starts[last + 1];
        let other_end = line_end(&chars, &starts, last + 1);
        let block = collect(&chars, block_start..block_end);
        let other = collect(&chars, other_start..other_end);
        let shift_by = (other_end - other_start + 1) as isize;
        Some(LineEdit {
            range: block_start..other_end,
            text: format!("{other}\n{block}"),
            selections: sels.iter().map(|s| shift(*s, shift_by)).collect(),
        })
    } else {
        if first == 0 {
            return None;
        }
        let other_start = starts[first - 1];
        let other_end = line_end(&chars, &starts, first - 1);
        let block = collect(&chars, block_start..block_end);
        let other = collect(&chars, other_start..other_end);
        let shift_by = -((other_end - other_start + 1) as isize);
        Some(LineEdit {
            range: other_start..block_end,
            text: format!("{block}\n{other}"),
            selections: sels.iter().map(|s| shift(*s, shift_by)).collect(),
        })
    }
}

/// Shift+Alt+Lên / Xuống: nhân đôi các dòng đang chọn. Vùng chọn đi theo bản sao phía dưới khi
/// `down`, và ở yên (tức là trên bản sao phía trên) khi không.
pub fn copy_lines(text: &str, sels: &[Sel], down: bool) -> LineEdit {
    let chars: Vec<char> = text.chars().collect();
    let starts = line_starts(&chars);
    let (first, last) = selected_line_span(&starts, sels);
    let block_start = starts[first];
    let block_end = line_end(&chars, &starts, last);
    let block = collect(&chars, block_start..block_end);
    let added = (block_end - block_start + 1) as isize;
    // Thay đúng khối đó bằng "khối\nkhối".
    LineEdit {
        range: block_start..block_end,
        text: format!("{block}\n{block}"),
        selections: if down {
            sels.iter().map(|s| shift(*s, added)).collect()
        } else {
            sels.to_vec()
        },
    }
}

/// Ctrl+Shift+K: xoá các dòng đang chọn, gồm cả ký tự xuống dòng.
pub fn delete_lines(text: &str, sels: &[Sel]) -> LineEdit {
    let chars: Vec<char> = text.chars().collect();
    let starts = line_starts(&chars);
    let (first, last) = selected_line_span(&starts, sels);
    let range = if last + 1 < starts.len() {
        starts[first]..starts[last + 1]
    } else if first > 0 {
        // Dòng cuối: xoá cả ký tự xuống dòng đứng trước nó.
        starts[first] - 1..chars.len()
    } else {
        0..chars.len()
    };
    // Con trỏ về dòng thay thế, giữ cùng cột nếu còn chỗ, như VS Code.
    let column = sels
        .first()
        .map(|s| s.head.saturating_sub(starts[line_of(&starts, s.head)]))
        .unwrap_or(0);
    let remaining: Vec<char> = chars
        .iter()
        .enumerate()
        .filter(|(i, _)| !range.contains(i))
        .map(|(_, c)| *c)
        .collect();
    let new_starts = line_starts(&remaining);
    let line = first.min(new_starts.len() - 1);
    let line_len = line_end(&remaining, &new_starts, line) - new_starts[line];
    LineEdit {
        range,
        text: String::new(),
        selections: vec![Sel::cursor(new_starts[line] + column.min(line_len))],
    }
}

fn indentation(chars: &[char], start: usize, end: usize) -> String {
    chars[start..end]
        .iter()
        .take_while(|c| **c == ' ' || **c == '\t')
        .collect()
}

/// Ctrl+Enter (dưới) và Ctrl+Shift+Enter (trên): chèn dòng trống, giữ thụt đầu dòng.
pub fn insert_line(text: &str, sels: &[Sel], below: bool) -> LineEdit {
    let chars: Vec<char> = text.chars().collect();
    let starts = line_starts(&chars);
    let line = line_of(&starts, sels.last().map(|s| s.head).unwrap_or(0));
    let start = starts[line];
    let end = line_end(&chars, &starts, line);
    let indent = indentation(&chars, start, end);
    if below {
        LineEdit {
            range: end..end,
            text: format!("\n{indent}"),
            selections: vec![Sel::cursor(end + 1 + indent.chars().count())],
        }
    } else {
        LineEdit {
            range: start..start,
            text: format!("{indent}\n"),
            selections: vec![Sel::cursor(start + indent.chars().count())],
        }
    }
}

/// Ctrl+L: chọn cả dòng; bấm tiếp thì chọn thêm dòng kế.
pub fn select_line(text: &str, sels: &[Sel]) -> Vec<Sel> {
    let chars: Vec<char> = text.chars().collect();
    let starts = line_starts(&chars);
    let (first, last) = selected_line_span(&starts, sels);
    let start = starts[first];
    let already = sels.iter().any(|s| s.start() == start && !s.is_empty());
    let last_line =
        if already && last + 1 < starts.len() && sels.iter().any(|s| s.end() == starts[last + 1]) {
            last + 1
        } else {
            last
        };
    let end = match starts.get(last_line + 1) {
        Some(next) => *next,
        None => chars.len(),
    };
    vec![Sel {
        head: end,
        tail: start,
    }]
}

/// Văn bản của dòng chứa con trỏ, kèm ký tự xuống dòng. Dùng cho Ctrl+C / Ctrl+X khi không chọn gì.
pub fn current_line_text(text: &str, sels: &[Sel]) -> (String, Range<usize>) {
    let chars: Vec<char> = text.chars().collect();
    let starts = line_starts(&chars);
    let line = line_of(&starts, sels.first().map(|s| s.head).unwrap_or(0));
    let start = starts[line];
    let end = match starts.get(line + 1) {
        Some(next) => *next,
        None => chars.len(),
    };
    let mut line_text = collect(&chars, start..end);
    if !line_text.ends_with('\n') {
        line_text.push('\n');
    }
    (line_text, start..end)
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Khoảng từ chứa vị trí `at`, hoặc `None` nếu không đứng trong từ.
pub fn word_at(text: &str, at: usize) -> Option<Range<usize>> {
    let chars: Vec<char> = text.chars().collect();
    let at = at.min(chars.len());
    let mut start = at;
    while start > 0 && is_word_char(chars[start - 1]) {
        start -= 1;
    }
    let mut end = at;
    while end < chars.len() && is_word_char(chars[end]) {
        end += 1;
    }
    (start < end).then_some(start..end)
}

fn find_from(chars: &[char], needle: &[char], from: usize) -> Option<usize> {
    if needle.is_empty() || chars.len() < needle.len() {
        return None;
    }
    (from..=chars.len() - needle.len()).find(|i| chars[*i..*i + needle.len()] == *needle)
}

/// Ctrl+D: nếu vùng chọn cuối rỗng thì chọn từ dưới con trỏ, nếu không thì thêm vùng chọn ở lần
/// xuất hiện kế tiếp (quay vòng về đầu file). Trả `None` nếu không có gì để thêm.
pub fn add_next_occurrence(text: &str, sels: &[Sel]) -> Option<Vec<Sel>> {
    let chars: Vec<char> = text.chars().collect();
    let last = *sels.last()?;
    if last.is_empty() {
        let word = word_at(text, last.head)?;
        let mut out = sels.to_vec();
        *out.last_mut()? = Sel {
            head: word.end,
            tail: word.start,
        };
        return Some(out);
    }
    let needle: Vec<char> = chars[last.start()..last.end()].to_vec();
    let taken = |at: usize| sels.iter().any(|s| s.start() == at);
    let found = find_from(&chars, &needle, last.end())
        .into_iter()
        .chain(find_from(&chars, &needle, 0))
        .find(|at| !taken(*at))?;
    let mut out = sels.to_vec();
    out.push(Sel {
        head: found + needle.len(),
        tail: found,
    });
    Some(out)
}

/// Ctrl+Shift+L: chọn mọi lần xuất hiện của vùng chọn hiện tại (hoặc của từ dưới con trỏ).
pub fn select_all_occurrences(text: &str, sels: &[Sel]) -> Option<Vec<Sel>> {
    let chars: Vec<char> = text.chars().collect();
    let last = *sels.last()?;
    let range = if last.is_empty() {
        word_at(text, last.head)?
    } else {
        last.start()..last.end()
    };
    let needle: Vec<char> = chars[range].to_vec();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = find_from(&chars, &needle, from) {
        out.push(Sel {
            head: at + needle.len(),
            tail: at,
        });
        from = at + needle.len();
    }
    (!out.is_empty()).then_some(out)
}

/// Ctrl+J: nối các dòng đang chọn (hoặc dòng hiện tại với dòng kế) bằng một dấu cách, bỏ thụt đầu
/// dòng của phần được nối vào.
pub fn join_lines(text: &str, sels: &[Sel]) -> Option<LineEdit> {
    let chars: Vec<char> = text.chars().collect();
    let starts = line_starts(&chars);
    let (first, mut last) = selected_line_span(&starts, sels);
    if first == last {
        last = first + 1;
    }
    if last >= starts.len() {
        return None;
    }
    let range = starts[first]..line_end(&chars, &starts, last);
    let mut joined = collect(&chars, starts[first]..line_end(&chars, &starts, first));
    let mut cursor = joined.chars().count();
    for line in first + 1..=last {
        let body: String = chars[starts[line]..line_end(&chars, &starts, line)]
            .iter()
            .skip_while(|c| **c == ' ' || **c == '\t')
            .collect();
        cursor = joined.chars().count();
        if !body.is_empty()
            && !joined.is_empty()
            && !joined.ends_with(' ')
            && !joined.ends_with('\t')
        {
            joined.push(' ');
        }
        joined.push_str(&body);
    }
    Some(LineEdit {
        selections: vec![Sel::cursor(starts[first] + cursor)],
        range,
        text: joined,
    })
}

fn bracket_pair(c: char) -> Option<(char, char, bool)> {
    // (ký tự cần tìm, ký tự cùng loại, tìm xuôi?)
    match c {
        '(' => Some((')', '(', true)),
        '[' => Some((']', '[', true)),
        '{' => Some(('}', '{', true)),
        ')' => Some(('(', ')', false)),
        ']' => Some(('[', ']', false)),
        '}' => Some(('{', '}', false)),
        _ => None,
    }
}

/// Ctrl+Shift+\: vị trí con trỏ mới ở cạnh ngoặc đối. Xét ký tự ngay sau con trỏ, rồi ngay trước.
pub fn matching_bracket(text: &str, at: usize) -> Option<usize> {
    let chars: Vec<char> = text.chars().collect();
    let candidates = [Some(at), at.checked_sub(1)];
    for index in candidates.into_iter().flatten() {
        let Some(c) = chars.get(index) else { continue };
        let Some((target, same, forward)) = bracket_pair(*c) else {
            continue;
        };
        let mut depth = 0usize;
        if forward {
            for (i, ch) in chars.iter().enumerate().skip(index + 1) {
                if *ch == same {
                    depth += 1;
                } else if *ch == target {
                    if depth == 0 {
                        return Some(i + 1);
                    }
                    depth -= 1;
                }
            }
        } else {
            for i in (0..index).rev() {
                let ch = chars[i];
                if ch == same {
                    depth += 1;
                } else if ch == target {
                    if depth == 0 {
                        return Some(i);
                    }
                    depth -= 1;
                }
            }
        }
        return None;
    }
    None
}

#[cfg(test)]
#[path = "line_ops_tests.rs"]
mod tests;
