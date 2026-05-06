use std::collections::HashMap;

use calamine::Data;

use crate::excel::cell_to_string;

pub fn build_headers(row: &[Data], trim_headers: bool) -> (Vec<String>, Vec<String>) {
    let mut warnings = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut headers = Vec::with_capacity(row.len());

    for (index, cell) in row.iter().enumerate() {
        let mut name = cell_to_string(cell);
        if trim_headers {
            name = name.trim().to_string();
        }

        if name.is_empty() {
            name = format!("column_{}", index + 1);
            warnings.push(format!(
                "blank header at column {} renamed to {name}",
                index + 1
            ));
        }

        let count = seen.entry(name.clone()).or_insert(0);
        *count += 1;
        if *count > 1 {
            let original = name.clone();
            name = format!("{name}_{}", *count);
            warnings.push(format!("duplicate header {original:?} renamed to {name:?}"));
        }

        headers.push(name);
    }

    if headers.is_empty() {
        warnings.push("sheet has no header row".to_string());
    }

    (headers, warnings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_and_deduplicates_headers() {
        let row = vec![
            Data::String(" Revenue ".to_string()),
            Data::String("Revenue".to_string()),
            Data::Empty,
        ];

        let (headers, warnings) = build_headers(&row, true);
        assert_eq!(headers, vec!["Revenue", "Revenue_2", "column_3"]);
        assert_eq!(warnings.len(), 2);
    }
}
