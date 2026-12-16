//! HTML end-to-end cases.

use crate::support::assert_fixtures;
use x2md::FileFormat;

#[test]
fn all_fixtures() {
    assert_fixtures("html", "input.html", FileFormat::Html);
}
