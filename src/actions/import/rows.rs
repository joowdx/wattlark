//! Reading, checksumming and copying a table's rows value for value. Every value is read with
//! its SQLite storage class (`typeof`), so the copy stores exactly what the source stores.

use std::borrow::Cow;

use futures::StreamExt;
use laravel::db::sqlx::AssertSqlSafe;
use laravel::db::{AnyConnection, AnyRow, Value};
use sha2::{Digest, Sha256};

/// Rows per multi-row INSERT, kept well inside SQLite's limit on bound parameters.
const MAX_BINDS: usize = 30_000;
const MAX_BATCH: usize = 500;

/// A table's columns in schema order, and the order its rows are read in.
#[derive(Debug, Clone)]
pub struct Layout {
    pub table: String,
    pub columns: Vec<String>,
    pub order: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
enum Cell {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
}

impl Layout {
    /// Primary-key order, or every column for a table without one, so the order never depends on
    /// rowids.
    pub async fn of(conn: &AnyConnection, table: &str) -> laravel::Result<Self> {
        let rows = conn
            .query("SELECT name, pk FROM pragma_table_info(?) ORDER BY cid")
            .bind(table)
            .select()
            .await?;
        let mut columns = Vec::with_capacity(rows.len());
        let mut keys = Vec::new();
        for row in &rows {
            let name: String = row.try_get(0)?;
            let pk: i64 = row.try_get(1)?;
            if pk > 0 {
                keys.push((pk, name.clone()));
            }
            columns.push(name);
        }
        keys.sort();
        let order = match keys.is_empty() {
            true => columns.clone(),
            false => keys.into_iter().map(|(_, name)| name).collect(),
        };
        Ok(Self {
            table: table.to_owned(),
            columns,
            order,
        })
    }

    /// The same table as this app names its columns: the owner's `password_hash` is `password`
    /// and every `login` is a `username`.
    pub fn renamed(&self) -> Self {
        let rename = |c: &String| match (self.table.as_str(), c.as_str()) {
            ("users", "password_hash") => "password".to_owned(),
            ("users" | "vendor_accounts", "login") => "username".to_owned(),
            _ => c.clone(),
        };
        Self {
            table: self.table.clone(),
            columns: self.columns.iter().map(rename).collect(),
            order: self.order.iter().map(rename).collect(),
        }
    }

    fn select(&self) -> String {
        let cells: Vec<String> = self
            .columns
            .iter()
            .map(|c| format!("typeof({0}), {0}", ident(c)))
            .collect();
        let order: Vec<String> = self.order.iter().map(|c| ident(c)).collect();
        format!(
            "SELECT {} FROM {} ORDER BY {}",
            cells.join(", "),
            ident(&self.table),
            order.join(", ")
        )
    }
}

pub fn ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

pub async fn count(conn: &AnyConnection, table: &str) -> laravel::Result<i64> {
    let sql = format!("SELECT count(*) FROM {}", ident(table));
    Ok(conn
        .query(AssertSqlSafe(sql))
        .scalar::<i64>()
        .await?
        .unwrap_or(0))
}

/// Lowercase hex SHA-256 over every value, each as a one-byte type tag, an 8-byte big-endian
/// length and its bytes, so the source and the copy can be compared.
pub async fn checksum(conn: &AnyConnection, layout: &Layout) -> laravel::Result<String> {
    let mut sha = Sha256::new();
    let mut rows = conn.query(AssertSqlSafe(layout.select())).cursor();
    while let Some(row) = rows.next().await {
        for cell in cells(&row?)? {
            let (tag, bytes): (u8, Cow<[u8]>) = match &cell {
                Cell::Null => (b'N', Cow::Borrowed(&[])),
                Cell::Integer(i) => (b'I', Cow::Owned(i.to_be_bytes().to_vec())),
                Cell::Real(r) => (b'R', Cow::Owned(r.to_be_bytes().to_vec())),
                Cell::Text(t) => (b'T', Cow::Borrowed(t.as_bytes())),
                Cell::Blob(b) => (b'B', Cow::Borrowed(b.as_slice())),
            };
            sha.update([tag]);
            sha.update((bytes.len() as u64).to_be_bytes());
            sha.update(&bytes);
        }
    }
    Ok(hex::encode(sha.finalize()))
}

/// Copies every row of `layout`'s table from `source` into `target`'s table of the same name.
pub async fn copy(
    source: &AnyConnection,
    target: &AnyConnection,
    layout: &Layout,
) -> laravel::Result<u64> {
    let into = layout.renamed();
    let width = layout.columns.len().max(1);
    let batch = (MAX_BINDS / width).clamp(1, MAX_BATCH);
    let mut rows = source.query(AssertSqlSafe(layout.select())).cursor();
    let mut pending = Vec::with_capacity(batch);
    let mut copied = 0;
    while let Some(row) = rows.next().await {
        pending.push(cells(&row?)?);
        if pending.len() == batch {
            copied += insert(target, &into, &pending).await?;
            pending.clear();
        }
    }
    if !pending.is_empty() {
        copied += insert(target, &into, &pending).await?;
    }
    Ok(copied)
}

async fn insert(
    target: &AnyConnection,
    layout: &Layout,
    rows: &[Vec<Cell>],
) -> laravel::Result<u64> {
    let columns: Vec<String> = layout.columns.iter().map(|c| ident(c)).collect();
    let one = format!("({})", vec!["?"; columns.len()].join(", "));
    let sql = format!(
        "INSERT INTO {} ({}) VALUES {}",
        ident(&layout.table),
        columns.join(", "),
        vec![one; rows.len()].join(", ")
    );
    let mut query = target.query(AssertSqlSafe(sql));
    for cell in rows.iter().flatten() {
        query = query.bind(match cell {
            Cell::Null => Value::BigInteger(None),
            Cell::Integer(i) => Value::BigInteger(Some(*i)),
            Cell::Real(r) => Value::Double(Some(*r)),
            Cell::Text(t) => Value::Text(Some(Cow::Borrowed(t))),
            Cell::Blob(b) => Value::Binary(Some(Cow::Borrowed(b))),
        });
    }
    Ok(query.insert().await?.rows_affected())
}

/// A row of `typeof(c), c` pairs.
fn cells(row: &AnyRow) -> laravel::Result<Vec<Cell>> {
    (0..row.len() / 2)
        .map(|i| {
            let at = 2 * i + 1;
            Ok(match row.try_get::<String>(2 * i)?.as_str() {
                "null" => Cell::Null,
                "integer" => Cell::Integer(row.try_get(at)?),
                "real" => Cell::Real(row.try_get(at)?),
                "text" => Cell::Text(row.try_get(at)?),
                "blob" => Cell::Blob(row.try_get(at)?),
                other => return Err(laravel::Error::msg(format!("unknown SQLite type {other}"))),
            })
        })
        .collect()
}
