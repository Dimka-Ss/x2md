//! HTML end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn headings_article_en() {
    assert_golden("html/headings-article-en/input.html", FileFormat::Html);
}

#[test]
fn headings_article_ru() {
    assert_golden("html/headings-article-ru/input.html", FileFormat::Html);
}

#[test]
fn headings_all_levels() {
    assert_golden("html/headings-all-levels/input.html", FileFormat::Html);
}

#[test]
fn headings_in_sections() {
    assert_golden("html/headings-in-sections/input.html", FileFormat::Html);
}

#[test]
fn unordered_list_en() {
    assert_golden("html/unordered-list-en/input.html", FileFormat::Html);
}

#[test]
fn ordered_list_ru() {
    assert_golden("html/ordered-list-ru/input.html", FileFormat::Html);
}

#[test]
fn list_items_with_paragraphs() {
    assert_golden(
        "html/list-items-with-paragraphs/input.html",
        FileFormat::Html,
    );
}

#[test]
fn list_with_links_and_code() {
    assert_golden("html/list-with-links-and-code/input.html", FileFormat::Html);
}

#[test]
fn links_absolute_en() {
    assert_golden("html/links-absolute-en/input.html", FileFormat::Html);
}

#[test]
fn links_relative_and_anchors_ru() {
    assert_golden(
        "html/links-relative-and-anchors-ru/input.html",
        FileFormat::Html,
    );
}

#[test]
fn links_mailto_and_tel() {
    assert_golden("html/links-mailto-and-tel/input.html", FileFormat::Html);
}

#[test]
fn links_query_and_ampersand() {
    assert_golden(
        "html/links-query-and-ampersand/input.html",
        FileFormat::Html,
    );
}

#[test]
fn inline_code() {
    assert_golden("html/inline-code/input.html", FileFormat::Html);
}

#[test]
fn code_block() {
    assert_golden("html/code-block/input.html", FileFormat::Html);
}

#[test]
fn bare_pre() {
    assert_golden("html/bare-pre/input.html", FileFormat::Html);
}

#[test]
fn code_with_markdown_syntax() {
    assert_golden(
        "html/code-with-markdown-syntax/input.html",
        FileFormat::Html,
    );
}

#[test]
fn table_simple() {
    assert_golden("html/table-simple/input.html", FileFormat::Html);
}

#[test]
fn table_cells_with_links_and_code() {
    assert_golden(
        "html/table-cells-with-links-and-code/input.html",
        FileFormat::Html,
    );
}

#[test]
fn table_ragged_and_empty_cells() {
    assert_golden(
        "html/table-ragged-and-empty-cells/input.html",
        FileFormat::Html,
    );
}

#[test]
fn script_style_markers() {
    assert_golden("html/script-style-markers/input.html", FileFormat::Html);
}

#[test]
fn script_style_markdown_syntax() {
    assert_golden(
        "html/script-style-markdown-syntax/input.html",
        FileFormat::Html,
    );
}

#[test]
fn body_only_script_and_style() {
    assert_golden(
        "html/body-only-script-and-style/input.html",
        FileFormat::Html,
    );
}
