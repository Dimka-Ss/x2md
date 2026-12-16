//! TSV end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn records() {
    assert_golden("tsv/records/input.tsv", FileFormat::Tsv);
}

#[test]
fn census_counties() {
    assert_golden("tsv/census-counties/input.tsv", FileFormat::Tsv);
}
