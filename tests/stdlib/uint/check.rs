use std::fmt::Debug;
use std::panic::{self, AssertUnwindSafe};

use crate::common::case::DispatchCase;
use crate::common::core::Expect;
use crate::common::unit::check_in;

/// Checks `cases` against one build of the program. Building it costs several times more than
/// running a case, which adds up in exhaustive tests.
pub fn check_all<C: DispatchCase + Debug>(cases: impl IntoIterator<Item = (C, Expect)>) {
    let program = C::program();

    for (case, expect) in cases {
        let description = format!("{case:?}");
        let tx = case.transaction();

        let result = panic::catch_unwind(AssertUnwindSafe(|| {
            check_in(&program, case.into_witness(), tx, expect);
        }));

        if let Err(panic) = result {
            eprintln!("failing case, expected {expect:?}: {description}");
            panic::resume_unwind(panic);
        }
    }
}
