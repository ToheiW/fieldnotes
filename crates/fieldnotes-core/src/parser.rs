use std::collections::HashSet;

use crate::types::{Student, StudentId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedQuickCapture {
    pub clean_text: String,
    pub student_ids: Vec<StudentId>,
    pub tag_names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureTrigger {
    Student(String),
    Tag(String),
}

/// Parses quick-capture input against a Class's Students list.
///
/// - Leading `@mention` prefixes (including `,` / `&` connectors and trailing `:` / `-`)
///   and all `#tag` tokens are stripped into structured `student_ids` and `tag_names`.
/// - Mid-sentence `@mention` tokens are replaced with the matched Student's plain `short_name`.
#[must_use]
pub fn parse_quick_capture(raw_input: &str, students: &[Student]) -> ParsedQuickCapture {
    let mut student_ids = Vec::new();
    let mut seen_students = HashSet::new();
    let mut tag_names = Vec::new();
    let mut seen_tags_lower = HashSet::new();

    let mut pos = skip_whitespace(raw_input, 0);
    let mut consumed_leading_mention = false;

    // Phase 1: strip leading-only @mention prefixes (and any leading #tags).
    loop {
        let rest = &raw_input[pos..];
        if rest.starts_with('@')
            && let Some((student, consumed)) = match_student_mention(rest, students)
        {
            push_unique_student(&mut student_ids, &mut seen_students, student.id);
            pos += consumed;
            consumed_leading_mention = true;
            pos = skip_whitespace(raw_input, pos);

            // Consume optional connector between consecutive leading mentions.
            let after_ws = &raw_input[pos..];
            if let Some(conn_len) = leading_connector_len(after_ws, students) {
                pos += conn_len;
                pos = skip_whitespace(raw_input, pos);
            }
            continue;
        }
        if rest.starts_with('#')
            && let Some((tag, consumed)) = match_hash_tag(rest)
        {
            push_unique_tag(&mut tag_names, &mut seen_tags_lower, tag);
            pos += consumed;
            pos = skip_whitespace(raw_input, pos);
            continue;
        }
        break;
    }

    if consumed_leading_mention {
        let rest = &raw_input[pos..];
        if let Some(ch) = rest.chars().next()
            && matches!(ch, ':' | '-' | '—' | ',')
        {
            pos += ch.len_utf8();
            pos = skip_whitespace(raw_input, pos);
        }
    }

    // Phase 2: walk remaining prose, replacing mid-sentence @mentions and stripping #tags.
    let body = &raw_input[pos..];
    let mut out = String::with_capacity(body.len());
    let mut idx = 0;

    while idx < body.len() {
        let rest = &body[idx..];
        let prev_char = body[..idx].chars().next_back();
        let at_boundary = prev_char.is_none_or(is_token_prefix_boundary);

        if at_boundary
            && rest.starts_with('@')
            && let Some((student, consumed)) = match_student_mention(rest, students)
        {
            push_unique_student(&mut student_ids, &mut seen_students, student.id);
            out.push_str(&student.short_name);
            idx += consumed;
            continue;
        }

        if at_boundary
            && rest.starts_with('#')
            && let Some((tag, consumed)) = match_hash_tag(rest)
        {
            push_unique_tag(&mut tag_names, &mut seen_tags_lower, tag);
            idx += consumed;
            continue;
        }

        if let Some(ch) = rest.chars().next() {
            out.push(ch);
            idx += ch.len_utf8();
        } else {
            break;
        }
    }

    ParsedQuickCapture {
        clean_text: collapse_spaces(&out),
        student_ids,
        tag_names,
    }
}

/// Detects an active trailing `@query` or `#query` token for inline autocomplete.
#[must_use]
pub fn active_capture_trigger(text: &str) -> Option<CaptureTrigger> {
    if text.is_empty() || text.ends_with(char::is_whitespace) {
        return None;
    }
    let token_start = trailing_token_start(text);
    let token = &text[token_start..];

    if let Some(rest) = token.strip_prefix('@') {
        let query = rest.trim_start_matches('"');
        return Some(CaptureTrigger::Student(query.to_owned()));
    }
    if let Some(rest) = token.strip_prefix('#') {
        let query = rest.trim_start_matches('"');
        return Some(CaptureTrigger::Tag(query.to_owned()));
    }
    None
}

/// Replaces the trailing `@query` token with a properly formatted `@mention` plus trailing space.
#[must_use]
pub fn apply_student_completion(text: &str, student: &Student) -> String {
    let token_start = trailing_token_start(text);
    let prefix = &text[..token_start];
    let formatted = if student.short_name.contains(char::is_whitespace) {
        format!("@\"{}\" ", student.short_name)
    } else {
        format!("@{} ", student.short_name)
    };
    format!("{prefix}{formatted}")
}

/// Replaces the trailing `#query` token with a properly formatted `#tag` plus trailing space.
#[must_use]
pub fn apply_tag_completion(text: &str, tag_name: &str) -> String {
    let token_start = trailing_token_start(text);
    let prefix = &text[..token_start];
    let formatted = if tag_name.contains(char::is_whitespace) {
        format!("#{:?} ", tag_name)
    } else {
        format!("#{tag_name} ")
    };
    format!("{prefix}{formatted}")
}

fn trailing_token_start(text: &str) -> usize {
    text.char_indices()
        .rfind(|(_, ch)| ch.is_whitespace())
        .map_or(0, |(idx, ch)| idx + ch.len_utf8())
}

fn push_unique_student(ids: &mut Vec<StudentId>, seen: &mut HashSet<StudentId>, id: StudentId) {
    if seen.insert(id) {
        ids.push(id);
    }
}

fn push_unique_tag(tags: &mut Vec<String>, seen_lower: &mut HashSet<String>, tag: String) {
    let trimmed = tag.trim();
    if trimmed.is_empty() {
        return;
    }
    if seen_lower.insert(trimmed.to_lowercase()) {
        tags.push(trimmed.to_owned());
    }
}

fn skip_whitespace(s: &str, mut pos: usize) -> usize {
    while let Some(ch) = s[pos..].chars().next() {
        if ch.is_whitespace() {
            pos += ch.len_utf8();
        } else {
            break;
        }
    }
    pos
}

fn leading_connector_len(after_ws: &str, students: &[Student]) -> Option<usize> {
    let connector = if after_ws.starts_with('&') || after_ws.starts_with(',') {
        1
    } else {
        return None;
    };
    let next_pos = skip_whitespace(after_ws, connector);
    let next_rest = &after_ws[next_pos..];
    if next_rest.starts_with('@') && match_student_mention(next_rest, students).is_some() {
        Some(connector)
    } else {
        None
    }
}

fn match_student_mention<'a>(rest: &str, students: &'a [Student]) -> Option<(&'a Student, usize)> {
    let after_at = rest.strip_prefix('@')?;

    // Quoted mention: @"Leo C."
    if let Some(after_quote) = after_at.strip_prefix('"') {
        let close_idx = after_quote.find('"')?;
        let candidate = after_quote[..close_idx].trim();
        if candidate.is_empty() {
            return None;
        }
        let matched = resolve_exact_or_unique_prefix(candidate, students)?;
        // '@' (1) + '"' (1) + close_idx + '"' (1)
        return Some((matched, 3 + close_idx));
    }

    // Unquoted mention: longest exact match against short_name or nickname first.
    let mut best: Option<(&'a Student, usize)> = None;
    for student in students {
        for label in student_labels(student) {
            if let Some(byte_len) = match_case_insensitive_prefix(after_at, label)
                && is_mention_end_boundary(&after_at[byte_len..])
            {
                let replace = match best {
                    None => true,
                    Some((_, prev_len)) => byte_len > prev_len,
                };
                if replace {
                    best = Some((student, 1 + byte_len));
                }
            }
        }
    }
    if best.is_some() {
        return best;
    }

    // Fallback: single-word unambiguous prefix match (e.g. @Mi -> Mia).
    let word_len = after_at
        .char_indices()
        .find(|(_, ch)| !ch.is_alphanumeric() && *ch != '-' && *ch != '_')
        .map_or(after_at.len(), |(i, _)| i);
    if word_len == 0 {
        return None;
    }
    let word = &after_at[..word_len];
    let matched = resolve_unique_prefix(word, students)?;
    Some((matched, 1 + word_len))
}

fn resolve_exact_or_unique_prefix<'a>(
    candidate: &str,
    students: &'a [Student],
) -> Option<&'a Student> {
    let lower = candidate.to_lowercase();
    for student in students {
        for label in student_labels(student) {
            if label.to_lowercase() == lower {
                return Some(student);
            }
        }
    }
    resolve_unique_prefix(candidate, students)
}

fn resolve_unique_prefix<'a>(prefix: &str, students: &'a [Student]) -> Option<&'a Student> {
    let lower = prefix.to_lowercase();
    let mut matched: Option<&'a Student> = None;
    for student in students {
        let hits = student_labels(student)
            .into_iter()
            .any(|label| label.to_lowercase().starts_with(&lower));
        if hits {
            if matched.is_some() {
                return None; // Ambiguous prefix
            }
            matched = Some(student);
        }
    }
    matched
}

fn student_labels(student: &Student) -> Vec<&str> {
    let mut labels = vec![student.short_name.as_str()];
    if let Some(nick) = student.nickname.as_deref()
        && !nick.trim().is_empty()
    {
        labels.push(nick);
    }
    labels
}

fn match_case_insensitive_prefix(haystack: &str, needle: &str) -> Option<usize> {
    let needle_chars: Vec<char> = needle.chars().collect();
    if needle_chars.is_empty() {
        return None;
    }
    let mut haystack_iter = haystack.char_indices();
    let mut end_byte = 0;
    for expected in needle_chars {
        let (idx, actual) = haystack_iter.next()?;
        if actual.to_lowercase().ne(expected.to_lowercase()) {
            return None;
        }
        end_byte = idx + actual.len_utf8();
    }
    Some(end_byte)
}

fn is_mention_end_boundary(tail: &str) -> bool {
    match tail.chars().next() {
        None => true,
        Some(ch) => !ch.is_alphanumeric() && ch != '_',
    }
}

fn is_token_prefix_boundary(ch: char) -> bool {
    ch.is_whitespace() || matches!(ch, '(' | '[' | '{' | '"' | '\'' | '—' | '–')
}

fn match_hash_tag(rest: &str) -> Option<(String, usize)> {
    let after_hash = rest.strip_prefix('#')?;
    if let Some(after_quote) = after_hash.strip_prefix('"') {
        let close_idx = after_quote.find('"')?;
        let name = after_quote[..close_idx].trim();
        if name.is_empty() {
            return None;
        }
        return Some((name.to_owned(), 3 + close_idx));
    }

    let token_len = after_hash
        .char_indices()
        .find(|(_, ch)| !ch.is_alphanumeric() && *ch != '-' && *ch != '_')
        .map_or(after_hash.len(), |(i, _)| i);
    if token_len == 0 {
        return None;
    }
    let name = &after_hash[..token_len];
    Some((name.to_owned(), 1 + token_len))
}

fn collapse_spaces(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut prev_space = false;
    for ch in input.trim().chars() {
        if ch.is_whitespace() {
            if !prev_space {
                result.push(' ');
                prev_space = true;
            }
        } else {
            result.push(ch);
            prev_space = false;
        }
    }
    result
}
