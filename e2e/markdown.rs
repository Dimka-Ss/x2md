//! Markdown end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn readme_like_ru() {
    assert_golden("markdown/readme-like-ru/input.md", FileFormat::Markdown);
}

#[test]
fn headings() {
    assert_golden("markdown/headings/input.md", FileFormat::Markdown);
}

#[test]
fn lists() {
    assert_golden("markdown/lists/input.md", FileFormat::Markdown);
}

#[test]
fn links() {
    assert_golden("markdown/links/input.md", FileFormat::Markdown);
}

#[test]
fn fenced_code() {
    assert_golden("markdown/fenced-code/input.md", FileFormat::Markdown);
}

#[test]
fn cyrillic() {
    assert_golden("markdown/cyrillic/input.md", FileFormat::Markdown);
}

#[test]
fn blank_lines_and_trailing_spaces() {
    assert_golden(
        "markdown/blank-lines-and-trailing-spaces/input.md",
        FileFormat::Markdown,
    );
}

#[test]
fn crlf_line_endings() {
    assert_golden("markdown/crlf-line-endings/input.md", FileFormat::Markdown);
}

#[test]
fn mixed_line_endings() {
    assert_golden("markdown/mixed-line-endings/input.md", FileFormat::Markdown);
}

#[test]
fn blockquote_and_html() {
    assert_golden(
        "markdown/blockquote-and-html/input.md",
        FileFormat::Markdown,
    );
}

#[test]
fn table() {
    assert_golden("markdown/table/input.md", FileFormat::Markdown);
}

#[test]
fn inline_syntax() {
    assert_golden("markdown/inline-syntax/input.md", FileFormat::Markdown);
}

#[test]
fn front_matter_and_extensions() {
    assert_golden(
        "markdown/front-matter-and-extensions/input.md",
        FileFormat::Markdown,
    );
}

#[test]
fn unicode_astral() {
    assert_golden("markdown/unicode-astral/input.md", FileFormat::Markdown);
}

#[test]
fn tabs_and_indentation() {
    assert_golden(
        "markdown/tabs-and-indentation/input.md",
        FileFormat::Markdown,
    );
}

#[test]
fn large_multibyte_boundary() {
    assert_golden(
        "markdown/large-multibyte-boundary/input.md",
        FileFormat::Markdown,
    );
}
