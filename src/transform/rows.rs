use calamine::Data;

use crate::excel::cell_to_string;

pub fn is_empty_row(row: &[Data]) -> bool {
    row.iter()
        .all(|cell| cell_to_string(cell).trim().is_empty())
}

pub fn normalize_row(row: &[Data], width: usize) -> Vec<String> {
    let mut out = Vec::with_capacity(width);
    for index in 0..width {
        let value = row.get(index).map(cell_to_string).unwrap_or_default();
        out.push(value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_row_detects_blank_cells() {
        assert!(is_empty_row(&[Data::Empty, Data::String(" ".to_string())]));
    }

    #[test]
    fn row_is_padded_to_width() {
        let row = vec![Data::String("a".to_string())];
        assert_eq!(normalize_row(&row, 3), vec!["a", "", ""]);
    }
}
