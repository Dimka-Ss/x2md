//! Markdown end-to-end cases.

use crate::support::assert_fixtures;
use x2md::FileFormat;

#[test]
fn all_fixtures() {
    assert_fixtures("markdown", "input.md", FileFormat::Markdown);
}
