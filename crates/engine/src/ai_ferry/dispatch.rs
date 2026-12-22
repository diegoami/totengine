//! The unit AI's dispatcher (#114): the routine `0x51b2bf`, called for one unit of the caller loop `0x51b414`, from the unpatched `civ2.bak` routine executed by
//! `tools/ai_dispatch_check.py` (evidence README §The unit AI's dispatcher).
//!
//! It refreshes the view (`0x46d7ed`, reported) and takes the active unit (`0x60764e`). A unit with movement spent (`+0xa` set) on go-to orders (`0x0c`) whose type
//! holds nothing (`+0x11` clear) skips the AI unless it is a role 2 unit for which the site test `0x56af1f(x, y, civ)` (reported) answers nonzero; any other unit runs
//! the unit AI (`0x50ee31`, reported). A unit the AI answered 0 for that has no moves left is done; every other unit that did not run the AI or whose AI answered 0 with moves left
//! is finished: when the job test `0x4a399a(unit)` (reported) says it has no job its whole movement is spent (`0x56cddc`, reported).
//!
//! **Not wired.** The answers of the AI, the site test and the job test, the allowance `0x568da2` and the moves left `0x568f99` are inputs.

/// What the dispatcher reads of the unit and the answers of its callees.
#[derive(Debug, Clone)]
pub struct DispatchInputs {
    pub slot: i32,
    pub at: (i32, i32),
    pub owner: i32,
    /// Spent movement `+0xa`, orders `+0x11`.
    pub spent: u8,
    pub orders: u8,
    /// The type's hold byte `+0x11` and role byte `+0x12`.
    pub hold: i8,
    pub role: i8,
    /// The answers of `0x50ee31`, `0x56af1f` and `0x4a399a`.
    pub ai: i32,
    pub site: i32,
    pub job: i32,
    /// The whole movement allowance `0x568da2(unit)` and the moves left `0x568f99(unit)`.
    pub allowance: u8,
    pub moves: i32,
}

/// What the dispatcher did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispatch {
    /// The calls reported, in order.
    pub calls: Vec<String>,
    /// The spent-movement byte afterwards.
    pub spent: u8,
}

/// `0x51b2bf`; see the module documentation.
pub fn dispatch(inp: &DispatchInputs) -> Dispatch {
    let mut calls = vec!["view".to_string()];
    let mut spent = inp.spent;
    let mut run_ai = true;
    if inp.spent != 0 && inp.orders == 0x0c && inp.hold == 0 {
        run_ai = false;
        if inp.role == 2 {
            calls.push(format!("site:{}:{}:{}", inp.at.0, inp.at.1, inp.owner));
            run_ai = inp.site != 0;
        }
    }
    let mut finish = !run_ai;
    if run_ai {
        calls.push("ai".to_string());
        finish = inp.ai == 0 && inp.moves != 0;
    }
    if finish {
        calls.push(format!("job:{}", inp.slot));
        if inp.job == 0 {
            calls.push(format!("spend:{}", inp.slot));
            spent = inp.allowance;
        }
    }
    Dispatch { calls, spent }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-dispatch-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::nums;

    #[test]
    fn native_dispatch_vectors() {
        let (mut ais, mut spends, mut sites) = (0usize, 0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-dispatch-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let g = nums(case);
            assert_eq!(g.len(), 13, "{line}");
            let inp = DispatchInputs {
                slot: g[0] as i32,
                at: (g[1] as i32, g[2] as i32),
                owner: g[3] as i32,
                spent: g[4] as u8,
                orders: g[5] as u8,
                hold: g[6] as i8,
                role: g[7] as i8,
                ai: g[8] as i32,
                site: g[9] as i32,
                job: g[10] as i32,
                allowance: g[11] as u8,
                moves: g[12] as i32,
            };
            let got = dispatch(&inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            assert_eq!(i64::from(got.spent), nums(want[0])[0], "spent\n{line}");
            assert_eq!(got.calls.join("+"), want[1], "calls\n{line}");
            ais += usize::from(got.calls.iter().any(|c| c == "ai"));
            spends += usize::from(got.calls.iter().any(|c| c.starts_with("spend:")));
            sites += usize::from(got.calls.iter().any(|c| c.starts_with("site:")));
        }
        assert_eq!((ais, spends, sites), (1732, 345, 145));
    }
}
