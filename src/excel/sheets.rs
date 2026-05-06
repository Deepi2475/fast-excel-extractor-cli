use crate::cli::SheetSelector;
use crate::errors::{Result, XlError};

#[derive(Debug, Clone)]
pub struct ResolvedSheet {
    pub name: String,
    pub index: usize,
}

pub fn resolve_sheet_selectors(
    sheet_names: &[String],
    selectors: &[SheetSelector],
) -> Result<Vec<ResolvedSheet>> {
    if sheet_names.is_empty() {
        return Err(XlError::Validation(
            "workbook contains no sheets".to_string(),
        ));
    }

    let selectors = if selectors.is_empty() {
        vec![SheetSelector::Index(1)]
    } else {
        selectors.to_vec()
    };

    let mut resolved = Vec::new();
    for selector in selectors {
        let sheet = match selector {
            SheetSelector::Index(index) => {
                let zero_based = index.checked_sub(1).ok_or_else(|| {
                    XlError::Validation(
                        "sheet index is 1-based; use 1 for the first sheet".to_string(),
                    )
                })?;

                let name = sheet_names
                    .get(zero_based)
                    .ok_or_else(|| XlError::SheetNotFound(index.to_string()))?;

                ResolvedSheet {
                    name: name.clone(),
                    index: zero_based,
                }
            }
            SheetSelector::Name(name) => {
                let index = sheet_names
                    .iter()
                    .position(|candidate| candidate == &name)
                    .ok_or_else(|| XlError::SheetNotFound(name.clone()))?;

                ResolvedSheet { name, index }
            }
        };

        if !resolved
            .iter()
            .any(|existing: &ResolvedSheet| existing.name == sheet.name)
        {
            resolved.push(sheet);
        }
    }

    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_first_sheet() {
        let sheets = vec!["A".to_string(), "B".to_string()];
        let resolved = resolve_sheet_selectors(&sheets, &[]).unwrap();
        assert_eq!(resolved[0].name, "A");
    }

    #[test]
    fn resolves_by_index_and_name() {
        let sheets = vec!["A".to_string(), "B".to_string()];
        let selectors = vec![
            SheetSelector::Index(2),
            SheetSelector::Name("A".to_string()),
        ];
        let resolved = resolve_sheet_selectors(&sheets, &selectors).unwrap();
        assert_eq!(resolved[0].name, "B");
        assert_eq!(resolved[1].name, "A");
    }
}
