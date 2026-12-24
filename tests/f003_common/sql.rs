//! Rows written as SQL, for the tests of what the database itself refuses.

use super::ledger::run;

/// A row's columns and their values as SQL.
pub type Values = Vec<(&'static str, String)>;

pub fn quoted(value: impl std::fmt::Display) -> String {
    format!("'{value}'")
}

/// `INSERT` of `row` with `changes` in place of its values.
pub fn insert(table: &str, row: &Values, changes: &[(&str, &str)]) -> String {
    let mut row: Vec<(&str, String)> = row.clone();
    for (column, value) in changes {
        row.retain(|(c, _)| c != column);
        row.push((column, (*value).to_owned()));
    }
    let (columns, values): (Vec<_>, Vec<_>) = row.into_iter().unzip();
    format!(
        "INSERT INTO {table} ({}) VALUES ({})",
        columns.join(", "),
        values.join(", ")
    )
}

pub async fn accepted(sql: &str) {
    if let Err(error) = run(sql).await {
        panic!("the database refused: {sql}\n{error}");
    }
}
