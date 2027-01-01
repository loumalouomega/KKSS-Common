//! Which number of a field row to read: a component, or the length of the row.

/// A choice made before the field's width is known.
#[derive(Clone, Copy, Debug)]
pub enum Component {
    Magnitude,
    Index(f64),
}

impl Component {
    /// `"mag"`, or a number as JavaScript prints it.
    pub fn parse(text: &str) -> Component {
        Component::Index(match text {
            "mag" => return Component::Magnitude,
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            "NaN" => f64::NAN,
            other => other.parse().unwrap_or(f64::NAN),
        })
    }

    /// The choice for rows of `width` numbers. A scalar field has only one. An
    /// index past the end, or NaN, reads 0; a fractional or infinite one reads NaN.
    pub fn of_rows(self, width: usize) -> RowValue {
        let column = match self {
            _ if width <= 1 => return RowValue { width: 1, column: Column::At(0) },
            Component::Magnitude => Column::Magnitude,
            Component::Index(v) if v.is_nan() || v >= width as f64 => Column::Constant(0.0),
            Component::Index(v) if v.fract() != 0.0 || !v.is_finite() || v < i64::MIN as f64 => {
                Column::Constant(f64::NAN)
            }
            Component::Index(v) => Column::At(v as i64),
        };
        RowValue { width, column }
    }
}

#[derive(Clone, Copy)]
enum Column {
    Magnitude,
    /// A negative index reads from the rows before, as `values[row * width + index]` does.
    At(i64),
    Constant(f64),
}

/// Reads one number per row.
#[derive(Clone, Copy)]
pub struct RowValue {
    width: usize,
    column: Column,
}

impl RowValue {
    /// NaN outside `values`.
    #[inline(always)]
    pub fn at(&self, values: &[f64], row: usize) -> f64 {
        let start = row as i64 * self.width as i64;
        match self.column {
            Column::Constant(v) => v,
            Column::At(offset) => number(values, start.saturating_add(offset)),
            Column::Magnitude => (0..self.width as i64)
                .fold(0.0, |sum, k| {
                    let v = number(values, start + k);
                    sum + v * v
                })
                .sqrt(),
        }
    }
}

#[inline(always)]
fn number(values: &[f64], index: i64) -> f64 {
    usize::try_from(index).ok().and_then(|i| values.get(i)).copied().unwrap_or(f64::NAN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components_read_like_javascript() {
        let v = [3.0, 4.0, 6.0, 8.0];
        let read = |text: &str, width: usize, row: usize| Component::parse(text).of_rows(width).at(&v, row);
        assert_eq!((read("mag", 2, 1), read("1", 2, 1), read("7", 1, 2)), (10.0, 8.0, 6.0));
        assert_eq!((read("2", 2, 0), read("NaN", 2, 0), read("Infinity", 2, 0)), (0.0, 0.0, 0.0));
        assert_eq!(read("-1", 2, 1), 4.0);
        for text in ["0.5", "-Infinity", "-1"] {
            assert!(read(text, 2, 0).is_nan());
        }
        assert!(read("mag", 2, 2).is_nan() && read("0", 1, 4).is_nan());
    }
}
