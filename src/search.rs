use crate::csv_loader::{LocalizationCsv, LocalizationRow};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalizationFilter {
    All,
    Missing
}

pub fn filter_rows<'a>(
    document:&'a LocalizationCsv,
    query: &str,
    filter: LocalizationFilter
) -> Vec<&'a LocalizationRow> {
    let query = query.trim().to_lowercase();

    return document
        .rows
        .iter()
        .filter(|row| matches_query(row, &query))
        .filter(|row| matches_filter(row, filter))
        .collect();
}

fn matches_query(row: &LocalizationRow, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }

    return row.key.to_lowercase().contains(query) ||
        row.values.iter().any(|value| value.to_lowercase().contains(query));
}

fn matches_filter(row: &LocalizationRow, filter: LocalizationFilter) -> bool {
    return match filter {
        LocalizationFilter::All => true,
        LocalizationFilter::Missing => row.values.iter().any(String::is_empty)
    };
}
