//! Isolated, safe-Rust derived table queries prototype.
//! Zero external dependencies, zero unsafe, no I/O, no new public syntax.

use std::cmp::Ordering;

pub const MAX_TABLE_ROWS: usize = 1_024;
pub const MAX_TABLE_COLUMNS: usize = 64;
pub const MAX_DERIVED_BYTES: usize = 65_536;
pub const MAX_NUMBER_LEN: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColKind {
    Text,
    Number,
    Flag,
}

impl ColKind {
    pub fn name(self) -> &'static str {
        match self {
            ColKind::Text => "text",
            ColKind::Number => "number",
            ColKind::Flag => "flag",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnDef {
    pub name: String,
    pub kind: ColKind,
}

/// Exact decimal representation normalized for deterministic comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactDecimal {
    negative: bool,
    int_part: String,
    frac_part: String,
}

impl ExactDecimal {
    pub fn parse(raw: &str) -> Result<Self, String> {
        if raw.is_empty() {
            return Err("number value must not be empty".to_string());
        }
        if raw.len() > MAX_NUMBER_LEN {
            return Err(format!(
                "number length {} exceeds limit {}",
                raw.len(),
                MAX_NUMBER_LEN
            ));
        }
        let (negative, rest) = if let Some(s) = raw.strip_prefix('-') {
            (true, s)
        } else if let Some(s) = raw.strip_prefix('+') {
            (false, s)
        } else {
            (false, raw)
        };
        if rest.is_empty() {
            return Err(format!("malformed number {:?}", raw));
        }
        let mut parts = rest.split('.');
        let int_raw = match parts.next() {
            Some(p) if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) => p,
            _ => return Err(format!("malformed number {:?}", raw)),
        };
        let frac_raw = match parts.next() {
            None => "",
            Some(f)
                if !f.is_empty()
                    && f.bytes().all(|b| b.is_ascii_digit())
                    && parts.next().is_none() =>
            {
                f
            }
            Some(_) => return Err(format!("malformed number {:?}", raw)),
        };

        let int_trimmed = int_raw.trim_start_matches('0');
        let int_part = if int_trimmed.is_empty() {
            "0".to_string()
        } else {
            int_trimmed.to_string()
        };
        let frac_part = frac_raw.trim_end_matches('0').to_string();
        let is_zero = int_part == "0" && frac_part.is_empty();
        Ok(Self {
            negative: if is_zero { false } else { negative },
            int_part,
            frac_part,
        })
    }

    pub fn display(&self) -> String {
        let mut out = String::new();
        if self.negative {
            out.push('-');
        }
        out.push_str(&self.int_part);
        if !self.frac_part.is_empty() {
            out.push('.');
            out.push_str(&self.frac_part);
        }
        out
    }

    fn cmp_magnitude(&self, other: &Self) -> Ordering {
        match self.int_part.len().cmp(&other.int_part.len()) {
            Ordering::Equal => match self.int_part.cmp(&other.int_part) {
                Ordering::Equal => self.frac_part.cmp(&other.frac_part),
                ord => ord,
            },
            ord => ord,
        }
    }
}

impl Ord for ExactDecimal {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.negative, other.negative) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => self.cmp_magnitude(other),
            (true, true) => other.cmp_magnitude(self),
        }
    }
}

impl PartialOrd for ExactDecimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cell {
    Text(String),
    Number(ExactDecimal),
    Flag(bool),
}

impl Cell {
    pub fn kind(&self) -> ColKind {
        match self {
            Cell::Text(_) => ColKind::Text,
            Cell::Number(_) => ColKind::Number,
            Cell::Flag(_) => ColKind::Flag,
        }
    }

    pub fn byte_size(&self) -> usize {
        match self {
            Cell::Text(s) => s.len(),
            Cell::Number(d) => d.int_part.len().saturating_add(d.frac_part.len()),
            Cell::Flag(_) => 1,
        }
    }

    pub fn display(&self) -> String {
        match self {
            Cell::Text(s) => format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")),
            Cell::Number(d) => d.display(),
            Cell::Flag(b) => b.to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareOp {
    Eq,
    Neq,
    Lt,
    Lte,
    Gt,
    Gte,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueryBudget {
    pub max_rows: usize,
    pub max_cols: usize,
    pub max_derived_bytes: usize,
}

impl Default for QueryBudget {
    fn default() -> Self {
        Self {
            max_rows: MAX_TABLE_ROWS,
            max_cols: MAX_TABLE_COLUMNS,
            max_derived_bytes: MAX_DERIVED_BYTES,
        }
    }
}

/// Immutable-by-query typed in-memory table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    schema: Vec<ColumnDef>,
    rows: Vec<Vec<Cell>>,
}

impl Table {
    pub fn new(
        schema: Vec<ColumnDef>,
        rows: Vec<Vec<Cell>>,
        budget: QueryBudget,
    ) -> Result<Self, String> {
        if schema.len() > budget.max_cols {
            return Err(format!(
                "column count {} exceeds limit {}",
                schema.len(),
                budget.max_cols
            ));
        }
        for (i, col) in schema.iter().enumerate() {
            if schema[..i].iter().any(|c| c.name == col.name) {
                return Err(format!("duplicate column {:?}", col.name));
            }
        }
        if rows.len() > budget.max_rows {
            return Err(format!(
                "row count {} exceeds limit {}",
                rows.len(),
                budget.max_rows
            ));
        }
        let mut total_bytes: usize = 0;
        for row in &rows {
            if row.len() != schema.len() {
                return Err(format!(
                    "row width {} does not match schema width {}",
                    row.len(),
                    schema.len()
                ));
            }
            for (cell, col) in row.iter().zip(&schema) {
                if cell.kind() != col.kind {
                    return Err(format!(
                        "type mismatch in column {:?}: expected {}, got {}",
                        col.name,
                        col.kind.name(),
                        cell.kind().name()
                    ));
                }
                total_bytes = total_bytes
                    .checked_add(cell.byte_size())
                    .ok_or_else(|| "derived byte budget overflow".to_string())?;
                if total_bytes > budget.max_derived_bytes {
                    return Err(format!(
                        "derived table size exceeds byte budget {}",
                        budget.max_derived_bytes
                    ));
                }
            }
        }
        Ok(Self { schema, rows })
    }

    pub fn schema(&self) -> &[ColumnDef] {
        &self.schema
    }

    pub fn rows(&self) -> &[Vec<Cell>] {
        &self.rows
    }

    pub fn column_index(&self, name: &str) -> Result<usize, String> {
        self.schema
            .iter()
            .position(|c| c.name == name)
            .ok_or_else(|| format!("unknown column {:?}", name))
    }

    /// Derived filter (`rows of T where col <op> literal`). Leaves `self` unchanged.
    pub fn filter(
        &self,
        column: &str,
        op: CompareOp,
        literal: &Cell,
        budget: QueryBudget,
    ) -> Result<Table, String> {
        let idx = self.column_index(column)?;
        let expected_kind = self.schema[idx].kind;
        if literal.kind() != expected_kind {
            return Err(format!(
                "type mismatch in where clause for column {:?}: expected {}, got {}",
                column,
                expected_kind.name(),
                literal.kind().name()
            ));
        }
        if expected_kind == ColKind::Flag && !matches!(op, CompareOp::Eq | CompareOp::Neq) {
            return Err(format!(
                "ordering comparison not allowed on flag column {:?}",
                column
            ));
        }

        let mut matched_indices = Vec::new();
        let mut derived_bytes: usize = 0;
        for (row_idx, row) in self.rows.iter().enumerate() {
            if compare_cells(&row[idx], op, literal) {
                if matched_indices.len() >= budget.max_rows {
                    return Err(format!(
                        "derived row count exceeds limit {}",
                        budget.max_rows
                    ));
                }
                let row_bytes = row_byte_size(row)?;
                derived_bytes = derived_bytes
                    .checked_add(row_bytes)
                    .ok_or_else(|| "derived byte budget overflow".to_string())?;
                if derived_bytes > budget.max_derived_bytes {
                    return Err(format!(
                        "derived table size exceeds byte budget {}",
                        budget.max_derived_bytes
                    ));
                }
                matched_indices.push(row_idx);
            }
        }

        let rows = matched_indices
            .into_iter()
            .map(|i| self.rows[i].clone())
            .collect();
        Ok(Table {
            schema: self.schema.clone(),
            rows,
        })
    }

    /// Derived stable sort (`T sorted by col`). Equal keys preserve original row order.
    pub fn sort_by(&self, column: &str, budget: QueryBudget) -> Result<Table, String> {
        let idx = self.column_index(column)?;
        if self.schema[idx].kind == ColKind::Flag {
            return Err(format!(
                "cannot sort by flag column {:?}: no total order defined",
                column
            ));
        }
        if self.rows.len() > budget.max_rows {
            return Err(format!(
                "derived row count {} exceeds limit {}",
                self.rows.len(),
                budget.max_rows
            ));
        }
        let mut derived_bytes: usize = 0;
        for row in &self.rows {
            derived_bytes = derived_bytes
                .checked_add(row_byte_size(row)?)
                .ok_or_else(|| "derived byte budget overflow".to_string())?;
            if derived_bytes > budget.max_derived_bytes {
                return Err(format!(
                    "derived table size exceeds byte budget {}",
                    budget.max_derived_bytes
                ));
            }
        }

        let mut order: Vec<usize> = (0..self.rows.len()).collect();
        order.sort_by(|&a, &b| cmp_cells_for_sort(&self.rows[a][idx], &self.rows[b][idx]));

        let rows = order.into_iter().map(|i| self.rows[i].clone()).collect();
        Ok(Table {
            schema: self.schema.clone(),
            rows,
        })
    }

    /// Derived column projection (`columns c1, c2 of T`). Preserves requested column order.
    pub fn project(&self, columns: &[&str], budget: QueryBudget) -> Result<Table, String> {
        if columns.is_empty() {
            return Err("projection must name at least one column".to_string());
        }
        if columns.len() > budget.max_cols {
            return Err(format!(
                "projected column count {} exceeds limit {}",
                columns.len(),
                budget.max_cols
            ));
        }
        let mut indices = Vec::with_capacity(columns.len());
        for (i, &name) in columns.iter().enumerate() {
            if columns[..i].contains(&name) {
                return Err(format!("duplicate projected column {:?}", name));
            }
            indices.push(self.column_index(name)?);
        }
        if self.rows.len() > budget.max_rows {
            return Err(format!(
                "derived row count {} exceeds limit {}",
                self.rows.len(),
                budget.max_rows
            ));
        }
        let mut derived_bytes: usize = 0;
        for row in &self.rows {
            for &idx in &indices {
                derived_bytes = derived_bytes
                    .checked_add(row[idx].byte_size())
                    .ok_or_else(|| "derived byte budget overflow".to_string())?;
                if derived_bytes > budget.max_derived_bytes {
                    return Err(format!(
                        "derived table size exceeds byte budget {}",
                        budget.max_derived_bytes
                    ));
                }
            }
        }

        let schema = indices.iter().map(|&i| self.schema[i].clone()).collect();
        let rows = self
            .rows
            .iter()
            .map(|r| indices.iter().map(|&i| r[i].clone()).collect())
            .collect();
        Ok(Table { schema, rows })
    }
}

fn row_byte_size(row: &[Cell]) -> Result<usize, String> {
    let mut sum: usize = 0;
    for cell in row {
        sum = sum
            .checked_add(cell.byte_size())
            .ok_or_else(|| "derived byte budget overflow".to_string())?;
    }
    Ok(sum)
}

fn compare_cells(left: &Cell, op: CompareOp, right: &Cell) -> bool {
    match (left, right) {
        (Cell::Flag(a), Cell::Flag(b)) => match op {
            CompareOp::Eq => a == b,
            CompareOp::Neq => a != b,
            _ => false,
        },
        _ => {
            let ord = cmp_cells_for_sort(left, right);
            match op {
                CompareOp::Eq => ord == Ordering::Equal,
                CompareOp::Neq => ord != Ordering::Equal,
                CompareOp::Lt => ord == Ordering::Less,
                CompareOp::Lte => ord != Ordering::Greater,
                CompareOp::Gt => ord == Ordering::Greater,
                CompareOp::Gte => ord != Ordering::Less,
            }
        }
    }
}

fn cmp_cells_for_sort(left: &Cell, right: &Cell) -> Ordering {
    match (left, right) {
        (Cell::Number(a), Cell::Number(b)) => a.cmp(b),
        (Cell::Text(a), Cell::Text(b)) => a.cmp(b),
        _ => Ordering::Equal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn num(s: &str) -> Cell {
        Cell::Number(ExactDecimal::parse(s).unwrap())
    }

    fn expenses_table() -> Table {
        let schema = vec![
            ColumnDef {
                name: "item".into(),
                kind: ColKind::Text,
            },
            ColumnDef {
                name: "amount".into(),
                kind: ColKind::Number,
            },
            ColumnDef {
                name: "paid".into(),
                kind: ColKind::Flag,
            },
        ];
        let rows = vec![
            vec![Cell::Text("Laptop".into()), num("900.00"), Cell::Flag(true)],
            vec![Cell::Text("Tea".into()), num("5.50"), Cell::Flag(true)],
            vec![Cell::Text("Monitor".into()), num("250"), Cell::Flag(false)],
            vec![Cell::Text("Desk".into()), num("250.00"), Cell::Flag(true)],
            vec![Cell::Text("Refund".into()), num("-40.25"), Cell::Flag(true)],
        ];
        Table::new(schema, rows, QueryBudget::default()).unwrap()
    }

    #[test]
    fn worked_expenses_pipeline_preserves_original_and_stable_ties() {
        let expenses = expenses_table();
        let original = expenses.clone();
        let budget = QueryBudget::default();

        let large = expenses
            .filter("amount", CompareOp::Gt, &num("100"), budget)
            .unwrap();
        let ordered = large.sort_by("amount", budget).unwrap();
        let report = ordered.project(&["item", "amount"], budget).unwrap();

        assert_eq!(expenses, original);
        assert_eq!(report.schema().len(), 2);
        assert_eq!(report.schema()[0].name, "item");
        assert_eq!(report.schema()[1].name, "amount");
        assert_eq!(report.rows().len(), 3);
        assert_eq!(report.rows()[0][0], Cell::Text("Monitor".into()));
        assert_eq!(report.rows()[1][0], Cell::Text("Desk".into()));
        assert_eq!(report.rows()[2][0], Cell::Text("Laptop".into()));
    }

    #[test]
    fn no_match_and_empty_input_retain_schema() {
        let expenses = expenses_table();
        let budget = QueryBudget::default();
        let empty = expenses
            .filter("amount", CompareOp::Gt, &num("5000"), budget)
            .unwrap();
        assert!(empty.rows().is_empty());
        assert_eq!(empty.schema(), expenses.schema());

        let sorted_empty = empty.sort_by("amount", budget).unwrap();
        assert!(sorted_empty.rows().is_empty());
        assert_eq!(sorted_empty.schema(), expenses.schema());
    }

    #[test]
    fn negative_exact_decimals_sort_correctly() {
        let expenses = expenses_table();
        let budget = QueryBudget::default();
        let sorted = expenses.sort_by("amount", budget).unwrap();
        assert_eq!(sorted.rows()[0][0], Cell::Text("Refund".into()));
        assert_eq!(sorted.rows()[0][1].display(), "-40.25");
        assert_eq!(sorted.rows()[1][0], Cell::Text("Tea".into()));
    }

    #[test]
    fn rejects_invalid_columns_types_duplicates_and_flag_ordering() {
        let expenses = expenses_table();
        let original = expenses.clone();
        let budget = QueryBudget::default();

        assert!(
            expenses
                .filter("missing", CompareOp::Eq, &num("1"), budget)
                .is_err()
        );
        assert!(
            expenses
                .filter("amount", CompareOp::Gt, &Cell::Text("100".into()), budget)
                .is_err()
        );
        assert!(
            expenses
                .filter("paid", CompareOp::Gt, &Cell::Flag(true), budget)
                .is_err()
        );
        assert!(expenses.sort_by("paid", budget).is_err());
        assert!(expenses.project(&["item", "item"], budget).is_err());
        assert!(expenses.project(&["unknown"], budget).is_err());
        assert_eq!(expenses, original);
    }

    #[test]
    fn enforces_budgets_before_derived_allocation() {
        let expenses = expenses_table();
        let tight = QueryBudget {
            max_rows: 1,
            max_cols: 3,
            max_derived_bytes: 1_024,
        };
        assert!(
            expenses
                .filter("amount", CompareOp::Gt, &num("100"), tight)
                .is_err()
        );
        assert!(expenses.sort_by("amount", tight).is_err());
        assert!(expenses.project(&["item", "amount"], tight).is_err());
    }

    #[test]
    fn supports_all_comparison_operators() {
        let expenses = expenses_table();
        let budget = QueryBudget::default();

        assert_eq!(
            expenses
                .filter("paid", CompareOp::Neq, &Cell::Flag(true), budget)
                .unwrap()
                .rows()
                .len(),
            1
        );
        assert_eq!(
            expenses
                .filter("amount", CompareOp::Lt, &num("0"), budget)
                .unwrap()
                .rows()
                .len(),
            1
        );
        assert_eq!(
            expenses
                .filter("amount", CompareOp::Lte, &num("5.50"), budget)
                .unwrap()
                .rows()
                .len(),
            2
        );
        assert_eq!(
            expenses
                .filter("amount", CompareOp::Gte, &num("250"), budget)
                .unwrap()
                .rows()
                .len(),
            3
        );
    }
}
