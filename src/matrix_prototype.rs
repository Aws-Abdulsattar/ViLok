//! Isolated, safe-Rust rectangular matrix prototype (#100).
//! Zero external dependencies, zero unsafe, no I/O, no new public syntax.

use crate::decimal::Decimal;

pub const MAX_MATRIX_ROWS: usize = 1_024;
pub const MAX_MATRIX_COLUMNS: usize = 1_024;
pub const MAX_MATRIX_ELEMENTS: usize = 1_048_576;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatrixLimits {
    pub max_rows: usize,
    pub max_columns: usize,
    pub max_elements: usize,
}

impl Default for MatrixLimits {
    fn default() -> Self {
        Self {
            max_rows: MAX_MATRIX_ROWS,
            max_columns: MAX_MATRIX_COLUMNS,
            max_elements: MAX_MATRIX_ELEMENTS,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matrix {
    rows: usize,
    columns: usize,
    elements: Vec<Decimal>,
}

impl Matrix {
    pub fn filled(
        rows: usize,
        columns: usize,
        value: Decimal,
        limits: MatrixLimits,
    ) -> Result<Self, String> {
        let total = checked_dimensions(rows, columns, limits)?;
        let mut elements = Vec::new();
        elements
            .try_reserve_exact(total)
            .map_err(|_| "matrix allocation could not be completed".to_string())?;
        elements.resize(total, value);
        Ok(Self {
            rows,
            columns,
            elements,
        })
    }

    pub fn from_rows(row_values: &[Vec<Decimal>], limits: MatrixLimits) -> Result<Self, String> {
        if row_values.is_empty() {
            return Err("a matrix must have at least one row".to_string());
        }
        let columns = row_values[0].len();
        if columns == 0 {
            return Err("a matrix must have at least one column".to_string());
        }
        if row_values.len() > limits.max_rows {
            return Err(format!(
                "row count {} exceeds limit {}",
                row_values.len(),
                limits.max_rows
            ));
        }
        if columns > limits.max_columns {
            return Err(format!(
                "column count {} exceeds limit {}",
                columns, limits.max_columns
            ));
        }
        for (index, row) in row_values.iter().enumerate() {
            if row.len() != columns {
                return Err(format!(
                    "row {} has {} columns, but row 1 has {}",
                    index + 1,
                    row.len(),
                    columns
                ));
            }
        }

        let total = checked_product(row_values.len(), columns, limits)?;
        let mut elements = Vec::new();
        elements
            .try_reserve_exact(total)
            .map_err(|_| "matrix allocation could not be completed".to_string())?;
        for row in row_values {
            elements.extend_from_slice(row);
        }
        Ok(Self {
            rows: row_values.len(),
            columns,
            elements,
        })
    }

    pub const fn rows(&self) -> usize {
        self.rows
    }

    pub const fn columns(&self) -> usize {
        self.columns
    }

    pub const fn len(&self) -> usize {
        self.elements.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    pub fn get(&self, row: usize, column: usize) -> Result<Decimal, String> {
        let index = checked_index(row, column, self.rows, self.columns)?;
        Ok(self.elements[index])
    }

    pub fn set(&mut self, row: usize, column: usize, value: Decimal) -> Result<(), String> {
        let index = checked_index(row, column, self.rows, self.columns)?;
        self.elements[index] = value;
        Ok(())
    }

    pub fn row(&self, row: usize) -> Result<Vec<Decimal>, String> {
        let position = checked_row(row, self.rows)?;
        let start = position
            .checked_mul(self.columns)
            .ok_or_else(|| "row offset overflow".to_string())?;
        let end = start
            .checked_add(self.columns)
            .ok_or_else(|| "row end overflow".to_string())?;
        let mut values = Vec::new();
        values
            .try_reserve_exact(self.columns)
            .map_err(|_| "matrix row allocation could not be completed".to_string())?;
        values.extend_from_slice(&self.elements[start..end]);
        Ok(values)
    }

    pub fn render(&self) -> String {
        let mut output = String::new();
        for (index, value) in self.elements.iter().enumerate() {
            if index > 0 {
                if index % self.columns == 0 {
                    output.push_str(" | ");
                } else {
                    output.push_str(", ");
                }
            }
            output.push_str(&value.to_string());
        }
        output
    }
}

pub(crate) fn checked_dimensions(
    rows: usize,
    columns: usize,
    limits: MatrixLimits,
) -> Result<usize, String> {
    if rows == 0 {
        return Err("matrix row count cannot be zero".to_string());
    }
    if columns == 0 {
        return Err("matrix column count cannot be zero".to_string());
    }
    if rows > limits.max_rows {
        return Err(format!(
            "row count {} exceeds limit {}",
            rows, limits.max_rows
        ));
    }
    if columns > limits.max_columns {
        return Err(format!(
            "column count {} exceeds limit {}",
            columns, limits.max_columns
        ));
    }
    checked_product(rows, columns, limits)
}

fn checked_product(rows: usize, columns: usize, limits: MatrixLimits) -> Result<usize, String> {
    let total = rows
        .checked_mul(columns)
        .ok_or_else(|| "matrix dimensions overflow total element count".to_string())?;
    if total > limits.max_elements {
        return Err(format!(
            "matrix element count {} exceeds limit {}",
            total, limits.max_elements
        ));
    }
    let memory_bytes = total
        .checked_mul(std::mem::size_of::<Decimal>())
        .ok_or_else(|| "matrix memory size overflow".to_string())?;
    if memory_bytes > isize::MAX as usize {
        return Err("matrix memory size exceeds the host allocation limit".to_string());
    }
    Ok(total)
}

fn checked_row(row: usize, rows: usize) -> Result<usize, String> {
    if row == 0 {
        return Err("matrix row index must be one-based; row 0 is invalid".to_string());
    }
    row.checked_sub(1)
        .filter(|position| *position < rows)
        .ok_or_else(|| format!("matrix row index {} is out of range", row))
}

fn checked_column(column: usize, columns: usize) -> Result<usize, String> {
    if column == 0 {
        return Err("matrix column index must be one-based; column 0 is invalid".to_string());
    }
    column
        .checked_sub(1)
        .filter(|position| *position < columns)
        .ok_or_else(|| format!("matrix column index {} is out of range", column))
}

fn checked_index(row: usize, column: usize, rows: usize, columns: usize) -> Result<usize, String> {
    let row_position = checked_row(row, rows)?;
    let column_position = checked_column(column, columns)?;
    row_position
        .checked_mul(columns)
        .and_then(|offset| offset.checked_add(column_position))
        .ok_or_else(|| "matrix index overflow".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(text: &str) -> Decimal {
        Decimal::parse(text).unwrap()
    }

    #[test]
    fn filled_matrix_is_rectangular_row_major_and_one_based() {
        let matrix = Matrix::filled(3, 4, number("0"), MatrixLimits::default()).unwrap();
        assert_eq!(matrix.rows(), 3);
        assert_eq!(matrix.columns(), 4);
        assert_eq!(matrix.len(), 12);
        assert!(!matrix.is_empty());
        assert_eq!(matrix.get(1, 1).unwrap(), number("0"));
        assert_eq!(matrix.get(3, 4).unwrap(), number("0"));
        assert_eq!(matrix.render(), "0, 0, 0, 0 | 0, 0, 0, 0 | 0, 0, 0, 0");
    }

    #[test]
    fn exact_values_update_atomically_and_rows_do_not_alias() {
        let mut matrix = Matrix::filled(2, 2, number("1.25"), MatrixLimits::default()).unwrap();
        matrix.set(1, 2, number("-17.500")).unwrap();
        assert_eq!(matrix.get(1, 2).unwrap(), number("-17.5"));
        let before = matrix.clone();
        assert!(matrix.set(0, 1, number("99")).is_err());
        assert!(matrix.set(3, 1, number("99")).is_err());
        assert_eq!(matrix, before);

        let mut row = matrix.row(1).unwrap();
        row[0] = number("999");
        assert_eq!(matrix.get(1, 1).unwrap(), number("1.25"));
    }

    #[test]
    fn rejects_zero_dimensions_overflow_and_row_limits() {
        assert!(Matrix::filled(0, 4, number("0"), MatrixLimits::default()).is_err());
        assert!(Matrix::filled(3, 0, number("0"), MatrixLimits::default()).is_err());
        assert!(Matrix::filled(usize::MAX, 2, number("0"), MatrixLimits::default()).is_err());
        assert!(
            Matrix::filled(
                2,
                2,
                number("0"),
                MatrixLimits {
                    max_rows: 1,
                    max_columns: 2,
                    max_elements: 4,
                }
            )
            .is_err()
        );
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn rejects_host_allocation_limit_before_reserving() {
        let decimal_bytes = std::mem::size_of::<Decimal>();
        let rows = (isize::MAX as usize) / decimal_bytes + 1;
        let result = Matrix::filled(
            rows,
            1,
            number("0"),
            MatrixLimits {
                max_rows: usize::MAX,
                max_columns: usize::MAX,
                max_elements: usize::MAX,
            },
        );
        assert_eq!(
            result,
            Err("matrix memory size exceeds the host allocation limit".to_string())
        );
    }

    #[test]
    fn rejects_ragged_rows_and_exposes_valid_first_and_last_rows() {
        assert!(
            Matrix::from_rows(
                &[vec![number("1"), number("2")], vec![number("3")],],
                MatrixLimits::default()
            )
            .is_err()
        );
        let matrix = Matrix::from_rows(
            &[
                vec![number("1"), number("2")],
                vec![number("3"), number("4")],
            ],
            MatrixLimits::default(),
        )
        .unwrap();
        assert_eq!(matrix.row(1).unwrap(), vec![number("1"), number("2")]);
        assert_eq!(matrix.row(2).unwrap(), vec![number("3"), number("4")]);
        assert_eq!(
            matrix.row(3),
            Err("matrix row index 3 is out of range".to_string())
        );
    }

    #[test]
    fn from_rows_checks_element_and_dimension_budgets_before_allocation() {
        let limits = MatrixLimits {
            max_rows: 2,
            max_columns: 2,
            max_elements: 3,
        };
        assert!(Matrix::filled(2, 2, number("0"), limits).is_err());
        assert!(
            Matrix::from_rows(
                &[vec![number("1"), number("2"), number("3")]],
                MatrixLimits {
                    max_rows: 2,
                    max_columns: 2,
                    max_elements: 10,
                }
            )
            .is_err()
        );
    }
}
