//! PipeWire links between ports, through `pw-link`.

use std::collections::HashSet;
use std::process::Command;

use anyhow::{Context, Result, bail};

/// (output port, input port), each as "node:port".
pub type Link = (String, String);

fn pw_link(args: &[&str]) -> Result<std::process::Output> {
    Command::new("pw-link")
        .args(args)
        .output()
        .context("running pw-link")
}

fn list(what: &str) -> Result<String> {
    Ok(String::from_utf8_lossy(&pw_link(&[what])?.stdout).into_owned())
}

/// Every output port, one per line.
pub fn outputs() -> Result<String> {
    list("-o")
}

/// Every input port, one per line.
pub fn inputs() -> Result<String> {
    list("-i")
}

/// Links that exist now.
pub fn current() -> Result<HashSet<Link>> {
    Ok(parse(&list("-l")?))
}

fn parse(text: &str) -> HashSet<Link> {
    let mut set = HashSet::new();
    let mut from = "";
    for line in text.lines() {
        if !line.starts_with(' ') {
            from = line;
        } else if let Some(to) = line.trim().strip_prefix("|-> ") {
            set.insert((from.to_owned(), to.to_owned()));
        }
    }
    set
}

pub fn connect(from: &str, to: &str) -> Result<()> {
    let out = pw_link(&[from, to])?;
    // It also fails when someone else made the link meanwhile: that is fine.
    if out.status.success() || current()?.contains(&(from.to_owned(), to.to_owned())) {
        return Ok(());
    }
    bail!("cannot link {from} to {to}")
}

/// Remove a link; one that is already gone is not an error.
pub fn disconnect(from: &str, to: &str) -> Result<()> {
    pw_link(&["-d", from, to]).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_each_link_once() {
        let text = "app:out_FL\n  |-> sink:in_FL\n  |-> meter:in\nsink:in_FL\n  |<- app:out_FL\n";
        let want = [("app:out_FL", "sink:in_FL"), ("app:out_FL", "meter:in")];
        assert_eq!(
            parse(text),
            want.map(|(a, b)| (a.to_owned(), b.to_owned())).into()
        );
    }
}
