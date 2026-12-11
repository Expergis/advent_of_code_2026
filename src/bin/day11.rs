use std::collections::BTreeMap;
use std::fs;
use std::io;

/// The operation performed on `acc` when the guard passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// acc = acc + value
    Add(i64),
    /// acc = value - acc
    SubFrom(i64),
}

/// A guard evaluated against the current `acc` before the operation runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cond {
    /// acc < bound
    Less(i64),
    /// acc > bound
    Greater(i64),
}

/// One parsed line: an operation plus an optional guard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    pub op: Op,
    pub cond: Option<Cond>,
}

fn parse_i64(token: &str, line_no: usize) -> io::Result<i64> {
    token.parse::<i64>().map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("line {line_no}: expected an integer, got {token:?}: {error}"),
        )
    })
}

fn invalid_line(line_no: usize, tokens: &[&str]) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("line {line_no}: unexpected tokens {tokens:?}"),
    )
}

fn parse_condition(rest: &[&str], line_no: usize) -> io::Result<Option<Cond>> {
    match rest.len() {
        0 => Ok(None),
        4 => {
            let bound = parse_i64(rest[3], line_no)?;
            match (rest[0], rest[1], rest[2]) {
                ("if", "acc", "<") => Ok(Some(Cond::Less(bound))),
                ("if", "acc", ">") => Ok(Some(Cond::Greater(bound))),
                _ => Err(invalid_line(line_no, rest)),
            }
        }
        _ => Err(invalid_line(line_no, rest)),
    }
}

/// Parse the whole program. Blank lines are ignored.
pub fn parse_program(input: &str) -> io::Result<Vec<Instruction>> {
    let mut program = Vec::new();

    for (index, raw_line) in input.lines().enumerate() {
        let line_no = index + 1;
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() < 5 || tokens[0] != "acc" || tokens[1] != "=" {
            return Err(invalid_line(line_no, &tokens));
        }

        // Two base forms:
        //   acc = acc + N ...
        //   acc = N - acc ...
        let (op, rest) = if tokens[2] == "acc" {
            if tokens[3] != "+" {
                return Err(invalid_line(line_no, &tokens));
            }
            let value = parse_i64(tokens[4], line_no)?;
            (Op::Add(value), &tokens[5..])
        } else {
            if tokens[3] != "-" || tokens[4] != "acc" {
                return Err(invalid_line(line_no, &tokens));
            }
            let value = parse_i64(tokens[2], line_no)?;
            (Op::SubFrom(value), &tokens[5..])
        };

        let cond = parse_condition(rest, line_no)?;
        program.push(Instruction { op, cond });
    }

    Ok(program)
}

//part 2
fn count_at(jumps: &BTreeMap<i64, i64>, y: i64) -> i64 {
    jumps.range(..=y).map(|(_, &d)| d).sum() // inclusive prefix sum
}

fn add(jumps: &mut BTreeMap<i64, i64>, k: i64, d: i64) {
    *jumps.entry(k).or_insert(0) += d; // merges duplicates, no manual dedup
}

fn moved(k: i64, d: i64, op: Op) -> (i64, i64) {
    match op {
        Op::Add(x) => (k + x, d),
        Op::SubFrom(x) => (x + 1 - k, -d), // note the +1
    }
}

fn apply(jumps: &BTreeMap<i64, i64>, ins: Instruction) -> BTreeMap<i64, i64> {
    let mut next = BTreeMap::new();

    // move the jumps the guard lets through; leave the rest alone
    for (&k, &d) in jumps {
        let affects = match ins.cond {
            None => true,
            Some(Cond::Less(y)) => k < y,
            Some(Cond::Greater(y)) => k > y,
        };
        let (nk, nd) = if affects { moved(k, d, ins.op) } else { (k, d) };
        *next.entry(nk).or_insert(0) += nd;
    }

    // add the two seam jumps (computed from the state BEFORE the move)
    match (ins.op, ins.cond) {
        (_, None) => {}
        (Op::Add(x), Some(Cond::Less(y))) => {
            let s = count_at(jumps, y - 1);
            *next.entry(y).or_insert(0) += s;
            *next.entry(y + x).or_insert(0) -= s;
        }
        (Op::Add(x), Some(Cond::Greater(y))) => {
            let s = count_at(jumps, y);
            *next.entry(y + 1).or_insert(0) -= s;
            *next.entry(y + 1 + x).or_insert(0) += s;
        }
        (Op::SubFrom(x), Some(Cond::Less(y))) => {
            let s = count_at(jumps, y - 1);
            *next.entry(y).or_insert(0) += s;
            *next.entry(x - y + 1).or_insert(0) += s;
        }
        (Op::SubFrom(x), Some(Cond::Greater(y))) => {
            let s = count_at(jumps, y);
            *next.entry(y + 1).or_insert(0) -= s;
            *next.entry(x - y).or_insert(0) -= s;
        }
    }

    next
}

pub fn main() -> io::Result<()> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "day11_input.txt".to_string());
    let text = fs::read_to_string(path)?;
    let program = parse_program(&text)?;

    let adds = program
        .iter()
        .filter(|i| matches!(i.op, Op::Add(_)))
        .count();
    let subs = program
        .iter()
        .filter(|i| matches!(i.op, Op::SubFrom(_)))
        .count();
    let guarded = program.iter().filter(|i| i.cond.is_some()).count();

    println!("parsed {} instructions", program.len());
    println!("  add: {adds}, sub-from: {subs}, guarded: {guarded}");

    let mut acc: i64 = 2026;

    //part 2
    const BIG: i64 = 1 << 61; // stands in for ±infinity

    let mut jumps = BTreeMap::new();
    jumps.insert(-BIG, 1);
    jumps.insert(BIG, -1);

    for ins in program {
        jumps = apply(&jumps, ins);
        if ins.cond.is_none()
            || ins.cond.is_some_and(|cond| match cond {
                Cond::Less(y) => acc < y,
                Cond::Greater(y) => acc > y,
            })
        {
            match ins.op {
                Op::Add(x) => acc = acc + x,
                Op::SubFrom(x) => acc = x - acc,
            }
        } else {
            continue;
        }
    }

    println!("Result = {acc}");

    println!("Part 2 Result = {}", count_at(&jumps, 2026));

    Ok(())
}
