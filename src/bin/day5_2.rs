use std::collections::BTreeSet;
use std::fs;

enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Octal,
    Backspace,
}

fn digits(number: i64) -> u32 {
    if number == 0 {
        1
    } else {
        number.checked_ilog10().unwrap_or(0) + 1
    }
}

fn force_four_digits(old_value: i64, new_value:i64)->i64{
    if digits(new_value) <= 4{
        return new_value;
    }else{
        return old_value;
    }
}

fn apply(button: &Button, value: i64) -> i64 {
    match *button {
        Button::Append(number) => {
            if value == 0 {
                number
            } else {
                return force_four_digits(value, value * 10i64.pow(digits(number)) + number);
                
            }
        }
        Button::Multiply(number) => return force_four_digits(value,value * number),
        Button::Divide(number) => return force_four_digits(value,value / number),
        Button::Replace(from, to) => value
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse::<i64>()
            .unwrap_or(0),
        Button::Octal => return force_four_digits(value, format!("{:o}", value).parse::<i64>().unwrap_or(0)),
        Button::Backspace => {
            if value < 10 {
                0
            } else {
                value / 10
            }
        }
    }
}

pub fn main() -> std::io::Result<()> {
    let input = fs::read_to_string("day5_input.txt")?;
    let mut buttons = Vec::new();

    for token in input.split_whitespace() {
        let text = token
            .strip_prefix('[')
            .and_then(|value| value.strip_suffix(']'))
            .unwrap_or(token);

        let button = if text == "oct" {
            Button::Octal
        } else if text == "bksp" {
            Button::Backspace
        } else if let Some(value) = text.strip_prefix('*') {
            Button::Multiply(value.parse().unwrap())
        } else if let Some(value) = text.strip_prefix('/') {
            Button::Divide(value.parse().unwrap())
        } else if let Some((from, to)) = text.split_once("->") {
            Button::Replace(from.parse().unwrap(), to.parse().unwrap())
        } else {
            Button::Append(text.parse().unwrap())
        };
        
        buttons.push(button);
    }

    let mut reachable: BTreeSet<i64> = BTreeSet::from([0i64]);
    let mut frontier: BTreeSet<i64> = BTreeSet::from([0i64]);

    loop {
        let mut next = BTreeSet::new();
        for &value in &frontier{
            for button in &buttons {
                let result = apply(button, value);
                reachable.insert(result);
                next.insert(result);
            }
        }
        if frontier == next{
            break; // no changes
        }
        frontier = next;
    } 

    let values:Vec<_> = reachable.iter().copied().collect();
    println!(
        "Reachable numbers: {}",
        values
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
    println!("Count = {}", values.len());
    println!("Total = {}", values.iter().sum::<i64>());

    Ok(())
}
