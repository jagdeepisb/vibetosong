use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct LyricLine<'a> {
    pub source_line: usize,
    pub text: &'a str,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Section<'a> {
    pub label: Option<&'a str>,
    pub source_line: usize,
    pub lines: Vec<LyricLine<'a>>,
}

pub fn parse(text: &str) -> Vec<Section<'_>> {
    let mut sections: Vec<Section<'_>> = Vec::new();

    for (index, raw_line) in text.lines().enumerate() {
        let source_line = index + 1;
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        if let Some(label) = heading(line) {
            sections.push(Section {
                label: Some(label),
                source_line,
                lines: Vec::new(),
            });
            continue;
        }

        if sections.is_empty() {
            sections.push(Section {
                label: None,
                source_line,
                lines: Vec::new(),
            });
        }
        if let Some(section) = sections.last_mut() {
            section.lines.push(LyricLine {
                source_line,
                text: line,
            });
        }
    }
    sections
}

fn heading(line: &str) -> Option<&str> {
    let label = line.strip_prefix('[')?.strip_suffix(']')?.trim();
    (!label.is_empty() && !label.contains(['[', ']'])).then_some(label)
}

fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
}

fn normalized_label(label: &str) -> String {
    label
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn warnings(sections: &[Section<'_>]) -> Vec<String> {
    let mut warnings = Vec::new();
    if sections.is_empty() {
        warnings.push("No lyric lines or section headings found.".into());
    }
    for section in sections {
        if section.label.is_none() {
            warnings.push(format!(
                "Unlabeled lyric starts on line {}.",
                section.source_line
            ));
        }
        if section.lines.is_empty() {
            warnings.push(format!(
                "Section on line {} has no lyric.",
                section.source_line
            ));
        }
        for line in &section.lines {
            if line.text.starts_with('[') && heading(line.text).is_none() {
                warnings.push(format!(
                    "Line {} starts with '[' but is not a section heading. Treated as lyric.",
                    line.source_line
                ));
            }
        }
    }
    warnings
}

#[derive(Debug, Serialize)]
pub struct Validation<'a> {
    pub valid: bool,
    pub missing_sections: Vec<&'a str>,
    pub lyric_line_count: usize,
}

pub fn validate<'a>(sections: &[Section<'_>], required: &'a [String]) -> Validation<'a> {
    let labels: BTreeSet<_> = sections
        .iter()
        .filter_map(|section| section.label.filter(|_| !section.lines.is_empty()))
        .map(normalized_label)
        .collect();
    let missing_sections: Vec<_> = required
        .iter()
        .map(String::as_str)
        .filter(|label| !labels.contains(&normalized_label(label)))
        .collect();
    let lyric_line_count = sections.iter().map(|section| section.lines.len()).sum();
    let valid = lyric_line_count > 0
        && missing_sections.is_empty()
        && sections.iter().all(|section| !section.lines.is_empty())
        && sections
            .iter()
            .flat_map(|section| &section.lines)
            .all(|line| !line.text.starts_with('['));
    Validation {
        valid,
        missing_sections,
        lyric_line_count,
    }
}

#[derive(Debug, Serialize)]
pub struct RepeatedLine {
    pub normalized: String,
    pub source_lines: Vec<usize>,
}

#[derive(Debug, Serialize)]
pub struct RepeatedSection {
    pub normalized_lines: Vec<String>,
    pub section_lines: Vec<usize>,
}

#[derive(Debug, Serialize)]
pub struct Repetition {
    pub word_count: usize,
    pub distinct_word_count: usize,
    pub lyric_line_count: usize,
    pub word_frequency: BTreeMap<String, usize>,
    pub repeated_lines: Vec<RepeatedLine>,
    pub repeated_sections: Vec<RepeatedSection>,
}

pub fn repetition(sections: &[Section<'_>]) -> Repetition {
    let mut word_frequency = BTreeMap::new();
    let mut line_locations = BTreeMap::<String, Vec<usize>>::new();
    let mut section_locations = BTreeMap::<Vec<String>, Vec<usize>>::new();
    let mut word_count = 0;
    let mut lyric_line_count = 0;

    for section in sections {
        let mut section_text = Vec::new();
        for line in &section.lines {
            lyric_line_count += 1;
            let line_words: Vec<_> = words(line.text).collect();
            word_count += line_words.len();
            for word in &line_words {
                *word_frequency.entry(word.clone()).or_insert(0) += 1;
            }
            if !line_words.is_empty() {
                let normalized = line_words.join(" ");
                line_locations
                    .entry(normalized.clone())
                    .or_default()
                    .push(line.source_line);
                section_text.push(normalized);
            }
        }
        if !section_text.is_empty() && section.label.is_some() {
            section_locations
                .entry(section_text)
                .or_default()
                .push(section.source_line);
        }
    }

    Repetition {
        word_count,
        distinct_word_count: word_frequency.len(),
        lyric_line_count,
        word_frequency,
        repeated_lines: line_locations
            .into_iter()
            .filter(|(_, locations)| locations.len() > 1)
            .map(|(normalized, source_lines)| RepeatedLine {
                normalized,
                source_lines,
            })
            .collect(),
        repeated_sections: section_locations
            .into_iter()
            .filter(|(_, locations)| locations.len() > 1)
            .map(|(normalized_lines, section_lines)| RepeatedSection {
                normalized_lines,
                section_lines,
            })
            .collect(),
    }
}

pub fn format_plain(sections: &[Section<'_>]) -> String {
    if sections.is_empty() {
        return String::new();
    }
    let blocks: Vec<_> = sections
        .iter()
        .map(|section| {
            let mut lines = Vec::new();
            if let Some(label) = section.label {
                lines.push(format!("[{label}]"));
            }
            lines.extend(section.lines.iter().map(|line| line.text.to_owned()));
            lines.join("\n")
        })
        .collect();
    format!("{}\n", blocks.join("\n\n"))
}
