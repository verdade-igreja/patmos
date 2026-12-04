//! Bold, italic and emphasis inside one slide line.
//!
//! Markers are `**bold**`, `*italic*` and `==emphasis==`. `**` is read before `*`. A marker opens
//! only when the same kind is not already open, at most one marker is nested inside another, and
//! a closer exists. The closer is the next marker of that kind at the same nesting level.
//! Different kinds nest one level (`**==a==**`, and `***a***` which is bold containing italic).
//! A `**` inside italic opens bold when italic is the only open marker, so `*a**b**c*` is italic,
//! then bold and italic, then italic.
//!
//! A marker of a kind that is already open, and that is not the closer of the innermost marker,
//! is literal text. That is same-kind nesting: `**==**a**==**` is bold and emphasis around the
//! characters `**a**`. An unclosed marker is literal text too. `\*`, `\=` and `\\` are escapes;
//! any other `\` is a backslash. Markup does not cross a `\n`: each line is parsed on its own.
//!
//! [`spans`] drops empty text and merges adjacent spans that carry the same flags. [`plain`] is
//! those spans joined, for search, the remote and OBS.
//!
//! [`wrap_selection`] toggles one marker on a character range of a single line. [`wrap_text`]
//! does the same for each line of a whole text: a marker never crosses a newline.

/// One run of a line with a single style.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub emphasis: bool,
}

/// Splits `line` into styled runs. See the module docs for the markers.
pub fn spans(line: &str) -> Vec<Span> {
    let mut out = Vec::new();
    for (index, part) in line.split('\n').enumerate() {
        if index > 0 {
            out.push(Span {
                text: "\n".to_owned(),
                bold: false,
                italic: false,
                emphasis: false,
            });
        }
        out.extend(parse(part, Active::empty()));
    }
    merge(out)
}

/// The line with markers removed. Unclosed markers and escapes stay as the characters they show.
pub fn plain(line: &str) -> String {
    let mut text = String::new();
    for span in spans(line) {
        text.push_str(&span.text);
    }
    text
}

/// Bold `**`, italic `*` or emphasis `==`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerKind {
    Bold,
    Italic,
    Emphasis,
}

impl MarkerKind {
    fn token(self) -> &'static str {
        match self {
            Self::Bold => "**",
            Self::Italic => "*",
            Self::Emphasis => "==",
        }
    }
}

/// Text after a marker is toggled, and the selection in character offsets.
///
/// `start == end` is a cursor. Offsets count Unicode scalars, the same way a text field does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marked {
    pub text: String,
    pub start: usize,
    pub end: usize,
}

/// Toggle `kind` on the character range `start..end` of one line.
///
/// An empty range inserts the marker pair with the cursor between the two tokens (`**|**`).
/// A range whose letters already all carry `kind` loses it, including when the range also
/// covers the marker characters. Any other range gains `kind`. The returned range is that
/// text, so a second call with it undoes the first.
///
/// A character can keep two styles. Adding a third drops emphasis, unless the new style is
/// italic, in which case italic replaces emphasis. `*`, `=` and `\` in the line are written
/// escaped, so a marker next to them stays a marker. Indexes past the ends are clamped, and a
/// reversed range is swapped. A newline is just another character: [`wrap_text`] splits lines.
pub fn wrap_selection(line: &str, start: usize, end: usize, kind: MarkerKind) -> Marked {
    wrap_line(line, start, end, kind)
}

/// Toggle `kind` on each line that `start..end` touches.
///
/// A cursor belongs to the line it sits on, including the position just before that line's
/// newline. The returned range runs from the first edited line's selection to the last, so a
/// second call removes the marker again.
pub fn wrap_text(text: &str, start: usize, end: usize, kind: MarkerKind) -> Marked {
    let (start, end) = ordered(text, start, end);
    if !text.contains('\n') {
        return wrap_line(text, start, end, kind);
    }
    let mut out = String::new();
    let mut out_chars = 0;
    let mut sel_start = None;
    let mut sel_end = end;
    let mut cursor = 0;
    for (index, line) in text.split('\n').enumerate() {
        if index > 0 {
            out.push('\n');
            out_chars += 1;
        }
        let line_chars = line.chars().count();
        let line_lo = cursor;
        let line_hi = cursor + line_chars;
        let affects = if start == end {
            line_lo <= start && start <= line_hi
        } else {
            start < line_hi && end > line_lo
        };
        if affects {
            let local_start = start.saturating_sub(line_lo).min(line_chars);
            let local_end = end.saturating_sub(line_lo).min(line_chars);
            let edited = wrap_line(line, local_start, local_end, kind);
            if sel_start.is_none() {
                sel_start = Some(out_chars + edited.start);
            }
            sel_end = out_chars + edited.end;
            out_chars += edited.text.chars().count();
            out.push_str(&edited.text);
        } else {
            out.push_str(line);
            out_chars += line_chars;
        }
        cursor = line_hi + 1;
    }
    Marked {
        text: out,
        start: sel_start.unwrap_or(start),
        end: sel_end,
    }
}

fn wrap_line(line: &str, start: usize, end: usize, kind: MarkerKind) -> Marked {
    let (start, end) = ordered(line, start, end);
    if start == end {
        return insert_around(line, start, end, kind);
    }
    let mut pieces = atoms(line);
    let b0 = char_to_byte(line, start);
    let b1 = char_to_byte(line, end);
    let selected: Vec<usize> = pieces
        .iter()
        .enumerate()
        .filter(|(_, atom)| atom.src.start < b1 && atom.src.end > b0)
        .map(|(index, _)| index)
        .collect();
    if selected.is_empty() {
        return insert_around(line, start, end, kind);
    }
    let turn_off = selected.iter().all(|&index| pieces[index].style.has(kind));
    for index in &selected {
        pieces[*index].style.set(kind, !turn_off);
    }
    let (text, places) = serialize(&pieces, kind);
    let first = selected[0];
    let last = selected[selected.len() - 1];
    Marked {
        text,
        start: places[first].0,
        end: places[last].1,
    }
}

fn ordered(text: &str, start: usize, end: usize) -> (usize, usize) {
    let len = text.chars().count();
    let start = start.min(len);
    let end = end.min(len);
    if start <= end {
        (start, end)
    } else {
        (end, start)
    }
}

fn insert_around(line: &str, start: usize, end: usize, kind: MarkerKind) -> Marked {
    let token = kind.token();
    let b0 = char_to_byte(line, start);
    let b1 = char_to_byte(line, end);
    let mut text = String::with_capacity(line.len() + token.len() * 2);
    text.push_str(&line[..b0]);
    text.push_str(token);
    text.push_str(&line[b0..b1]);
    text.push_str(token);
    text.push_str(&line[b1..]);
    let token_chars = token.chars().count();
    let new_start = start + token_chars;
    Marked {
        text,
        start: new_start,
        end: new_start + (end - start),
    }
}

fn char_to_byte(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map(|(byte, _)| byte)
        .unwrap_or(text.len())
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Style {
    bold: bool,
    italic: bool,
    emphasis: bool,
}

impl Style {
    fn from_active(active: Active) -> Self {
        Self {
            bold: active.bold,
            italic: active.italic,
            emphasis: active.emphasis,
        }
    }

    fn has(self, kind: MarkerKind) -> bool {
        match kind {
            MarkerKind::Bold => self.bold,
            MarkerKind::Italic => self.italic,
            MarkerKind::Emphasis => self.emphasis,
        }
    }

    fn set(&mut self, kind: MarkerKind, on: bool) {
        match kind {
            MarkerKind::Bold => self.bold = on,
            MarkerKind::Italic => self.italic = on,
            MarkerKind::Emphasis => self.emphasis = on,
        }
    }
}

struct Atom {
    ch: char,
    /// Bytes of `line` that produced [`Self::ch`], including a leading `\`.
    src: std::ops::Range<usize>,
    style: Style,
}

/// Content characters of one line, in order, with the style [`parse`] would give them.
///
/// Marker characters that actually open or close are not atoms. A literal `*` or `=` is.
fn atoms(line: &str) -> Vec<Atom> {
    let mut out = Vec::new();
    collect(line, 0, Active::empty(), &mut out);
    out
}

fn collect(text: &str, base: usize, active: Active, out: &mut Vec<Atom>) {
    let style = Style::from_active(active);
    let mut i = 0;
    while i < text.len() {
        if let Some(skip) = escape_len(&text[i..]) {
            let ch = text[i + 1..].chars().next().unwrap();
            out.push(Atom {
                ch,
                src: (base + i)..(base + i + skip),
                style,
            });
            i += skip;
            continue;
        }
        if let Some(marker) = longest_marker(&text[i..]) {
            let can_open = !active.has(marker) && active.depth() < 2;
            if can_open
                && let Some(close) =
                    find_closer(text, i + marker.len(), marker, active.with(marker))
            {
                collect(
                    &text[i + marker.len()..close],
                    base + i + marker.len(),
                    active.with(marker),
                    out,
                );
                i = close + marker.len();
                continue;
            }
            for ch in marker.token().chars() {
                let len = ch.len_utf8();
                out.push(Atom {
                    ch,
                    src: (base + i)..(base + i + len),
                    style,
                });
                i += len;
            }
            continue;
        }
        let ch = text[i..].chars().next().unwrap();
        let len = ch.len_utf8();
        out.push(Atom {
            ch,
            src: (base + i)..(base + i + len),
            style,
        });
        i += len;
    }
}

/// `(open, close)` for a run. Three styles cannot be written: emphasis is dropped, except
/// when the style just requested was italic, which replaces emphasis instead.
fn delimiters(style: Style, prefer: MarkerKind) -> (&'static str, &'static str) {
    let italic = prefer == MarkerKind::Italic;
    match (style.bold, style.italic, style.emphasis, italic) {
        (true, true, true, true) => ("***", "***"),
        (true, true, true, false) => ("**==", "==**"),
        (true, true, false, _) => ("***", "***"),
        (true, false, true, _) => ("**==", "==**"),
        (false, true, true, _) => ("*==", "==*"),
        (true, false, false, _) => ("**", "**"),
        (false, true, false, _) => ("*", "*"),
        (false, false, true, _) => ("==", "=="),
        (false, false, false, _) => ("", ""),
    }
}

/// Writes `atoms` with markers. `places[i]` is the character range of that atom in the result.
fn serialize(atoms: &[Atom], prefer: MarkerKind) -> (String, Vec<(usize, usize)>) {
    let mut text = String::new();
    let mut chars = 0;
    let mut places = vec![(0, 0); atoms.len()];
    let mut i = 0;
    while i < atoms.len() {
        let style = atoms[i].style;
        let mut j = i + 1;
        while j < atoms.len() && atoms[j].style == style {
            j += 1;
        }
        let (open, close) = delimiters(style, prefer);
        text.push_str(open);
        chars += open.chars().count();
        for (offset, atom) in atoms[i..j].iter().enumerate() {
            let at = i + offset;
            places[at].0 = chars;
            if matches!(atom.ch, '*' | '=' | '\\') {
                text.push('\\');
                chars += 1;
            }
            text.push(atom.ch);
            chars += 1;
            places[at].1 = chars;
        }
        text.push_str(close);
        chars += close.chars().count();
        i = j;
    }
    (text, places)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Marker {
    Bold,
    Italic,
    Emphasis,
}

impl Marker {
    fn token(self) -> &'static str {
        match self {
            Marker::Bold => "**",
            Marker::Italic => "*",
            Marker::Emphasis => "==",
        }
    }

    fn len(self) -> usize {
        self.token().len()
    }
}

#[derive(Clone, Copy)]
struct Active {
    bold: bool,
    italic: bool,
    emphasis: bool,
}

impl Active {
    fn empty() -> Self {
        Self {
            bold: false,
            italic: false,
            emphasis: false,
        }
    }

    fn has(self, marker: Marker) -> bool {
        match marker {
            Marker::Bold => self.bold,
            Marker::Italic => self.italic,
            Marker::Emphasis => self.emphasis,
        }
    }

    fn depth(self) -> u8 {
        u8::from(self.bold) + u8::from(self.italic) + u8::from(self.emphasis)
    }

    fn with(self, marker: Marker) -> Self {
        let mut next = self;
        match marker {
            Marker::Bold => next.bold = true,
            Marker::Italic => next.italic = true,
            Marker::Emphasis => next.emphasis = true,
        }
        next
    }
}

fn parse(text: &str, active: Active) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut buf = String::new();
    let mut i = 0;
    while i < text.len() {
        if let Some(skip) = escape_len(&text[i..]) {
            buf.push(text[i + 1..].chars().next().unwrap());
            i += skip;
            continue;
        }
        if let Some(marker) = longest_marker(&text[i..]) {
            let can_open = !active.has(marker) && active.depth() < 2;
            if can_open
                && let Some(close) =
                    find_closer(text, i + marker.len(), marker, active.with(marker))
            {
                push_buf(&mut spans, &mut buf, active);
                spans.extend(parse(&text[i + marker.len()..close], active.with(marker)));
                i = close + marker.len();
                continue;
            }
            buf.push_str(marker.token());
            i += marker.len();
            continue;
        }
        let ch = text[i..].chars().next().unwrap();
        buf.push(ch);
        i += ch.len_utf8();
    }
    push_buf(&mut spans, &mut buf, active);
    spans
}

/// Index of the closer for `seeking`, which is already open in `active`.
///
/// A `**` inside italic would also start with the italic closer `*`. When bold is not open yet,
/// that `**` nests bold instead of closing italic. When bold is already open, the first `*` closes
/// italic, which is how `***a***` becomes bold containing italic.
fn find_closer(text: &str, mut i: usize, seeking: Marker, active: Active) -> Option<usize> {
    while i < text.len() {
        if let Some(skip) = escape_len(&text[i..]) {
            i += skip;
            continue;
        }
        if seeking == Marker::Italic
            && text[i..].starts_with("**")
            && !active.has(Marker::Bold)
            && active.depth() < 2
            && let Some(close) = find_closer(text, i + 2, Marker::Bold, active.with(Marker::Bold))
        {
            i = close + 2;
            continue;
        }
        if text[i..].starts_with(seeking.token()) {
            return Some(i);
        }
        if let Some(marker) = longest_marker(&text[i..]) {
            let can_nest = marker != seeking && !active.has(marker) && active.depth() < 2;
            if can_nest
                && let Some(close) =
                    find_closer(text, i + marker.len(), marker, active.with(marker))
            {
                i = close + marker.len();
                continue;
            }
            i += marker.len();
            continue;
        }
        i += text[i..].chars().next().unwrap().len_utf8();
    }
    None
}

fn longest_marker(text: &str) -> Option<Marker> {
    if text.starts_with("==") {
        Some(Marker::Emphasis)
    } else if text.starts_with("**") {
        Some(Marker::Bold)
    } else if text.starts_with('*') {
        Some(Marker::Italic)
    } else {
        None
    }
}

/// Byte length of `\*`, `\=` or `\\` at the start of `text`.
fn escape_len(text: &str) -> Option<usize> {
    let mut chars = text.chars();
    if chars.next() != Some('\\') {
        return None;
    }
    match chars.next() {
        Some('*' | '=' | '\\') => Some(2),
        _ => None,
    }
}

fn push_buf(spans: &mut Vec<Span>, buf: &mut String, active: Active) {
    if buf.is_empty() {
        return;
    }
    spans.push(Span {
        text: std::mem::take(buf),
        bold: active.bold,
        italic: active.italic,
        emphasis: active.emphasis,
    });
}

fn merge(spans: Vec<Span>) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    for span in spans {
        if span.text.is_empty() {
            continue;
        }
        if let Some(last) = out.last_mut()
            && last.bold == span.bold
            && last.italic == span.italic
            && last.emphasis == span.emphasis
        {
            last.text.push_str(&span.text);
        } else {
            out.push(span);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{MarkerKind, Span, atoms, plain, spans, wrap_selection, wrap_text};

    fn span(text: &str, bold: bool, italic: bool, emphasis: bool) -> Span {
        Span {
            text: text.to_owned(),
            bold,
            italic,
            emphasis,
        }
    }

    #[test]
    fn plain_text_is_one_unmarked_span() {
        assert_eq!(spans("hello"), vec![span("hello", false, false, false)]);
        assert_eq!(spans(""), Vec::<Span>::new());
        assert_eq!(spans("a = b"), vec![span("a = b", false, false, false)]);
    }

    #[test]
    fn each_marker() {
        assert_eq!(spans("**bold**"), vec![span("bold", true, false, false)]);
        assert_eq!(spans("*italic*"), vec![span("italic", false, true, false)]);
        assert_eq!(
            spans("==emphasis=="),
            vec![span("emphasis", false, false, true)]
        );
        assert_eq!(spans("**ação**"), vec![span("ação", true, false, false)]);
    }

    #[test]
    fn different_kinds_nest_one_level() {
        assert_eq!(spans("**==a==**"), vec![span("a", true, false, true)]);
        assert_eq!(spans("==*b*=="), vec![span("b", false, true, true)]);
        assert_eq!(spans("*==c==*"), vec![span("c", false, true, true)]);
        assert_eq!(spans("***both***"), vec![span("both", true, true, false)]);
        assert_eq!(
            spans("**a *b* c**"),
            vec![
                span("a ", true, false, false),
                span("b", true, true, false),
                span(" c", true, false, false),
            ]
        );
        assert_eq!(
            spans("*a**b**c*"),
            vec![
                span("a", false, true, false),
                span("b", true, true, false),
                span("c", false, true, false),
            ]
        );
        // A third kind would be a second nesting level, so those markers stay as text.
        assert_eq!(spans("**==*a*==**"), vec![span("*a*", true, false, true)]);
    }

    #[test]
    fn same_kind_nesting_is_literal_text() {
        assert_eq!(
            spans("**==**a**==**"),
            vec![span("**a**", true, false, true)]
        );
        assert_eq!(spans("*==*a*==*"), vec![span("*a*", false, true, true)]);
        // The nearest `**` closes. These are two bold runs, not one run with asterisks in it.
        assert_eq!(
            spans("**a **b** c**"),
            vec![
                span("a ", true, false, false),
                span("b", false, false, false),
                span(" c", true, false, false),
            ]
        );
    }

    #[test]
    fn escapes() {
        assert_eq!(spans(r"\*"), vec![span("*", false, false, false)]);
        assert_eq!(spans(r"\="), vec![span("=", false, false, false)]);
        assert_eq!(spans(r"\\"), vec![span("\\", false, false, false)]);
        assert_eq!(
            spans(r"**a \* b**"),
            vec![span("a * b", true, false, false)]
        );
        assert_eq!(
            spans(r"**a \*\* b**"),
            vec![span("a ** b", true, false, false)]
        );
        assert_eq!(
            spans(r"\\*a*"),
            vec![
                span("\\", false, false, false),
                span("a", false, true, false),
            ]
        );
        assert_eq!(spans(r"\n"), vec![span("\\n", false, false, false)]);
        assert_eq!(spans("\\"), vec![span("\\", false, false, false)]);
    }

    #[test]
    fn unclosed_markers_are_literal() {
        assert_eq!(spans("**bold"), vec![span("**bold", false, false, false)]);
        assert_eq!(spans("*italic"), vec![span("*italic", false, false, false)]);
        assert_eq!(spans("==em"), vec![span("==em", false, false, false)]);
        assert_eq!(
            spans("**==a=="),
            vec![
                span("**", false, false, false),
                span("a", false, false, true),
            ]
        );
        assert_eq!(spans("a * b"), vec![span("a * b", false, false, false)]);
    }

    #[test]
    fn empty_markers_are_dropped() {
        assert_eq!(spans("****"), Vec::<Span>::new());
        assert_eq!(spans("===="), Vec::<Span>::new());
        assert_eq!(spans("**====**"), Vec::<Span>::new());
        assert_eq!(spans("** **"), vec![span(" ", true, false, false)]);
    }

    #[test]
    fn markers_at_line_ends() {
        assert_eq!(spans("**end**"), vec![span("end", true, false, false)]);
        assert_eq!(spans("==end=="), vec![span("end", false, false, true)]);
        assert_eq!(spans("*end*"), vec![span("end", false, true, false)]);
        assert_eq!(
            spans("hello **world**"),
            vec![
                span("hello ", false, false, false),
                span("world", true, false, false),
            ]
        );
        assert_eq!(spans("end**"), vec![span("end**", false, false, false)]);
        assert_eq!(spans("**start"), vec![span("**start", false, false, false)]);
    }

    #[test]
    fn adjacent_equal_styles_merge() {
        assert_eq!(spans("**a****b**"), vec![span("ab", true, false, false)]);
        assert_eq!(
            spans("**a**b**c**"),
            vec![
                span("a", true, false, false),
                span("b", false, false, false),
                span("c", true, false, false),
            ]
        );
    }

    #[test]
    fn markup_does_not_span_lines() {
        assert_eq!(plain("**a\nb**"), "**a\nb**");
        assert_eq!(
            spans("**a**\n**b**"),
            vec![
                span("a", true, false, false),
                span("\n", false, false, false),
                span("b", true, false, false),
            ]
        );
    }

    #[test]
    fn plain_drops_markers() {
        assert_eq!(plain("**==a==**"), "a");
        assert_eq!(plain("just text"), "just text");
        assert_eq!(plain(r"\* == \= \\"), "* == = \\");
        assert_eq!(plain("**no"), "**no");
        assert_eq!(plain(""), "");
        assert_eq!(plain("**a****b**"), "ab");
        assert_eq!(plain("**==**a**==**"), "**a**");
    }

    fn picked(marked: &super::Marked) -> String {
        marked
            .text
            .chars()
            .skip(marked.start)
            .take(marked.end - marked.start)
            .collect()
    }

    /// The walker and [`spans`] name the same runs. A drift here would toggle the wrong letters.
    #[test]
    fn atoms_carry_the_same_styles_as_spans() {
        for line in [
            "hello",
            "**bold**",
            "*italic*",
            "==emphasis==",
            "**==a==**",
            "***both***",
            "*a**b**c*",
            "**==**a**==**",
            r"\* == \= \\",
            "**no",
            "a * b",
            "",
            "**a****b**",
        ] {
            let mut grouped: Vec<Span> = Vec::new();
            for atom in atoms(line) {
                if let Some(last) = grouped.last_mut()
                    && last.bold == atom.style.bold
                    && last.italic == atom.style.italic
                    && last.emphasis == atom.style.emphasis
                {
                    last.text.push(atom.ch);
                } else {
                    grouped.push(span(
                        &atom.ch.to_string(),
                        atom.style.bold,
                        atom.style.italic,
                        atom.style.emphasis,
                    ));
                }
            }
            assert_eq!(grouped, spans(line), "{line}");
        }
    }

    #[test]
    fn wrap_selection_toggles_each_marker() {
        let cases = [
            (MarkerKind::Bold, "**hello**"),
            (MarkerKind::Italic, "*hello*"),
            (MarkerKind::Emphasis, "==hello=="),
        ];
        for (kind, wrapped) in cases {
            let once = wrap_selection("hello", 0, 5, kind);
            assert_eq!(once.text, wrapped);
            assert_eq!(picked(&once), "hello");
            let twice = wrap_selection(&once.text, once.start, once.end, kind);
            assert_eq!(twice.text, "hello");
            assert_eq!((twice.start, twice.end), (0, 5));
        }
        // The range may include the marker characters and still turn the style off.
        assert_eq!(
            wrap_selection("**hello**", 0, 9, MarkerKind::Bold).text,
            "hello"
        );
        assert_eq!(
            wrap_selection("*hello*", 0, 7, MarkerKind::Italic).text,
            "hello"
        );
        assert_eq!(
            wrap_selection("==hello==", 0, 9, MarkerKind::Emphasis).text,
            "hello"
        );
        let middle = wrap_selection("say hello there", 4, 9, MarkerKind::Bold);
        assert_eq!(middle.text, "say **hello** there");
        assert_eq!(picked(&middle), "hello");
        assert_eq!(
            wrap_selection(&middle.text, middle.start, middle.end, MarkerKind::Bold).text,
            "say hello there"
        );
    }

    #[test]
    fn empty_selection_inserts_markers_with_the_cursor_between() {
        let end = wrap_selection("hello", 5, 5, MarkerKind::Bold);
        assert_eq!(end.text, "hello****");
        assert_eq!((end.start, end.end), (7, 7));
        let start = wrap_selection("hello", 0, 0, MarkerKind::Italic);
        assert_eq!(start.text, "**hello");
        assert_eq!((start.start, start.end), (1, 1));
        let middle = wrap_selection("ab", 1, 1, MarkerKind::Emphasis);
        assert_eq!(middle.text, "a====b");
        assert_eq!((middle.start, middle.end), (3, 3));
        // A cursor inside an existing marker inserts another pair. It does not unwrap.
        let inside = wrap_selection("**he**", 3, 3, MarkerKind::Bold);
        assert_eq!(inside.text, "**h****e**");
        assert_eq!((inside.start, inside.end), (5, 5));
    }

    #[test]
    fn partial_selection_inside_a_wrap_loses_that_style() {
        let off = wrap_selection("**hello world**", 2, 7, MarkerKind::Bold);
        assert_eq!(off.text, "hello** world**");
        assert_eq!(
            spans(&off.text),
            vec![
                span("hello", false, false, false),
                span(" world", true, false, false),
            ]
        );
        let on = wrap_selection(&off.text, off.start, off.end, MarkerKind::Bold);
        assert_eq!(on.text, "**hello world**");
    }

    #[test]
    fn bold_and_italic_stay_distinct_and_a_third_style_replaces_one() {
        let italic = wrap_selection("**hello**", 2, 7, MarkerKind::Italic);
        assert_eq!(italic.text, "***hello***");
        assert_eq!(spans(&italic.text), vec![span("hello", true, true, false)]);
        assert_eq!(
            wrap_selection("***hello***", 3, 8, MarkerKind::Bold).text,
            "*hello*"
        );
        assert_eq!(
            wrap_selection("***hello***", 3, 8, MarkerKind::Italic).text,
            "**hello**"
        );
        assert_eq!(
            wrap_selection("**==a==**", 4, 5, MarkerKind::Bold).text,
            "==a=="
        );
        assert_eq!(
            wrap_selection("**==a==**", 4, 5, MarkerKind::Emphasis).text,
            "**a**"
        );
        // Bold and emphasis are already both set, so italic takes emphasis's place.
        let replaced = wrap_selection("**==a==**", 4, 5, MarkerKind::Italic);
        assert_eq!(replaced.text, "***a***");
        assert_eq!(spans(&replaced.text), vec![span("a", true, true, false)]);
    }

    #[test]
    fn wrap_selection_uses_character_offsets_and_clamps() {
        let once = wrap_selection("ação", 0, 4, MarkerKind::Bold);
        assert_eq!(once.text, "**ação**");
        assert_eq!(picked(&once), "ação");
        assert_eq!(
            wrap_selection(&once.text, once.start, once.end, MarkerKind::Bold).text,
            "ação"
        );
        assert_eq!(wrap_selection("hi", 9, 1, MarkerKind::Bold).text, "h**i**");
        let end = wrap_selection("hi", 9, 9, MarkerKind::Bold);
        assert_eq!(end.text, "hi****");
        assert_eq!((end.start, end.end), (4, 4));
    }

    #[test]
    fn editing_a_line_escapes_marker_characters_that_are_text() {
        let on = wrap_selection("**hello", 2, 7, MarkerKind::Bold);
        assert_eq!(on.text, r"\*\***hello**");
        assert_eq!(plain(&on.text), "**hello");
        assert_eq!(
            spans(&on.text),
            vec![
                span("**", false, false, false),
                span("hello", true, false, false),
            ]
        );
        let word = wrap_selection("a * b", 4, 5, MarkerKind::Bold);
        assert_eq!(word.text, "a \\* **b**");
        assert_eq!(plain(&word.text), "a * b");
        assert_eq!(
            spans(&word.text),
            vec![
                span("a * ", false, false, false),
                span("b", true, false, false),
            ]
        );
    }

    #[test]
    fn wrap_text_wraps_each_line_and_a_second_call_removes_it() {
        let once = wrap_text("hello\nworld", 0, 11, MarkerKind::Bold);
        assert_eq!(once.text, "**hello**\n**world**");
        let twice = wrap_text(&once.text, once.start, once.end, MarkerKind::Bold);
        assert_eq!(twice.text, "hello\nworld");
        let end = wrap_text("hello\nworld", 5, 5, MarkerKind::Bold);
        assert_eq!(end.text, "hello****\nworld");
        assert_eq!((end.start, end.end), (7, 7));
        let word = wrap_text("hello\nworld", 6, 6, MarkerKind::Italic);
        assert_eq!(word.text, "hello\n**world");
        assert_eq!((word.start, word.end), (7, 7));
    }
}
