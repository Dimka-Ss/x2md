use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn basic_utf8_table() {
    assert_golden("csv/basic-utf8-table/input.csv", FileFormat::Csv);
}

#[test]
fn empty_fields_and_leading_zeros() {
    assert_golden(
        "csv/empty-fields-and-leading-zeros/input.csv",
        FileFormat::Csv,
    );
}

#[test]
fn quoted_commas_and_quotes() {
    assert_golden("csv/quoted-commas-and-quotes/input.csv", FileFormat::Csv);
}

#[test]
fn multiline_fields() {
    assert_golden("csv/multiline-fields/input.csv", FileFormat::Csv);
}

#[test]
fn markdown_cell_escaping() {
    assert_golden("csv/markdown-cell-escaping/input.csv", FileFormat::Csv);
}

#[test]
fn spaces_and_tabs() {
    assert_golden("csv/spaces-and-tabs/input.csv", FileFormat::Csv);
}

#[test]
fn lf_line_endings() {
    assert_golden("csv/lf-line-endings/input.csv", FileFormat::Csv);
}

#[test]
fn crlf_line_endings() {
    assert_golden("csv/crlf-line-endings/input.csv", FileFormat::Csv);
}

#[test]
fn missing_final_newline() {
    assert_golden("csv/missing-final-newline/input.csv", FileFormat::Csv);
}

#[test]
fn utf8_bom_quoted_header() {
    assert_golden("csv/utf8-bom-quoted-header/input.csv", FileFormat::Csv);
}
