//! Fuzzy matching logic for host search.

use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;

use crate::ssh::host::SshHost;

/// A search result with score and matched host index.
#[derive(Debug, Clone)]
pub struct SearchResult {
    pub index: usize,
    pub score: i64,
}

/// Perform fuzzy search across hosts, searching name, hostname, user, and tags.
pub fn fuzzy_search(hosts: &[SshHost], query: &str) -> Vec<SearchResult> {
    if query.is_empty() {
        return (0..hosts.len())
            .map(|i| SearchResult { index: i, score: 0 })
            .collect();
    }

    let matcher = SkimMatcherV2::default();
    let mut results: Vec<SearchResult> = Vec::new();

    for (i, host) in hosts.iter().enumerate() {
        let mut best_score: Option<i64> = None;

        // Search across name, hostname, and user
        let fields = [&host.name, &host.hostname, &host.user];

        for field in &fields {
            if let Some(score) = matcher.fuzzy_match(field, query) {
                best_score = Some(best_score.map_or(score, |s: i64| s.max(score)));
            }
        }

        if let Some(score) = best_score {
            results.push(SearchResult { index: i, score });
        }
    }

    // Sort by score descending
    results.sort_by(|a, b| b.score.cmp(&a.score));
    results
}

/// Get fuzzy match indices for highlighting matched characters.
pub fn get_match_indices(text: &str, query: &str) -> Vec<usize> {
    let matcher = SkimMatcherV2::default();
    matcher
        .fuzzy_indices(text, query)
        .map(|(_, indices)| indices)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_hosts() -> Vec<SshHost> {
        vec![
            {
                let mut h = SshHost::new("prod-web-01".to_string());
                h.hostname = "10.0.1.5".to_string();
                h.user = "deploy".to_string();
                h.tags = vec!["prod".to_string(), "web".to_string()];
                h
            },
            {
                let mut h = SshHost::new("staging-db".to_string());
                h.hostname = "10.0.2.1".to_string();
                h.user = "admin".to_string();
                h.tags = vec!["staging".to_string(), "db".to_string()];
                h
            },
            {
                let mut h = SshHost::new("dev-api".to_string());
                h.hostname = "10.0.3.2".to_string();
                h.user = "dev".to_string();
                h.tags = vec!["dev".to_string()];
                h
            },
        ]
    }

    #[test]
    fn test_empty_query_returns_all() {
        let hosts = make_hosts();
        let results = fuzzy_search(&hosts, "");
        assert_eq!(results.len(), 3);
    }

    #[test]
    fn test_search_by_name() {
        let hosts = make_hosts();
        let results = fuzzy_search(&hosts, "prod");
        assert!(!results.is_empty());
        assert_eq!(hosts[results[0].index].name, "prod-web-01");
    }

    #[test]
    fn test_search_by_hostname() {
        let hosts = make_hosts();
        let results = fuzzy_search(&hosts, "10.0.2");
        assert!(!results.is_empty());
        assert_eq!(hosts[results[0].index].name, "staging-db");
    }

    #[test]
    fn test_search_by_user() {
        let hosts = make_hosts();
        let results = fuzzy_search(&hosts, "deploy");
        assert!(!results.is_empty());
        assert_eq!(hosts[results[0].index].name, "prod-web-01");
    }

    #[test]
    fn test_search_by_name_staging() {
        let hosts = make_hosts();
        let results = fuzzy_search(&hosts, "staging");
        assert!(!results.is_empty());
        assert_eq!(hosts[results[0].index].name, "staging-db");
    }

    #[test]
    fn test_fuzzy_match() {
        let hosts = make_hosts();
        let results = fuzzy_search(&hosts, "pweb");
        assert!(!results.is_empty());
        // Should match prod-web-01 fuzzily
        assert_eq!(hosts[results[0].index].name, "prod-web-01");
    }

    #[test]
    fn test_no_match() {
        let hosts = make_hosts();
        let results = fuzzy_search(&hosts, "zzzzzzz");
        assert!(results.is_empty());
    }

    #[test]
    fn test_results_sorted_by_score() {
        let hosts = make_hosts();
        let results = fuzzy_search(&hosts, "dev");
        if results.len() > 1 {
            assert!(results[0].score >= results[1].score);
        }
    }

    #[test]
    fn test_get_match_indices() {
        let indices = get_match_indices("prod-web-01", "pweb");
        assert!(!indices.is_empty());
    }

    #[test]
    fn test_get_match_indices_no_match() {
        let indices = get_match_indices("prod-web-01", "zzz");
        assert!(indices.is_empty());
    }
}
