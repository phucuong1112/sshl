//! Tag-based filtering for hosts.

use crate::ssh::host::SshHost;

/// Parse a search query for tag filters.
/// Words starting with `#` are tag filters (e.g. `#prod`).
/// All other words are fuzzy text query terms.
pub fn parse_tag_filter(query: &str) -> (String, Vec<String>) {
    let mut text_query = String::new();
    let mut tags = Vec::new();

    for part in query.split_whitespace() {
        if let Some(tag_str) = part.strip_prefix('#') {
            let t = tag_str.trim().to_lowercase();
            if !t.is_empty() {
                tags.push(t);
            }
        } else {
            if !text_query.is_empty() {
                text_query.push(' ');
            }
            text_query.push_str(part);
        }
    }

    (text_query, tags)
}

/// Filter hosts by tags (all specified tags must match).
pub fn filter_by_tags(hosts: &[SshHost], tags: &[String]) -> Vec<usize> {
    if tags.is_empty() {
        return (0..hosts.len()).collect();
    }

    hosts
        .iter()
        .enumerate()
        .filter(|(_, host)| {
            let host_tags: Vec<String> = host.tags.iter().map(|t| t.to_lowercase()).collect();
            tags.iter().all(|t| host_tags.contains(t))
        })
        .map(|(i, _)| i)
        .collect()
}

/// Combined filter: fuzzy search + tag filtering.
pub fn combined_filter(hosts: &[SshHost], query: &str) -> Vec<usize> {
    let (text_query, tags) = parse_tag_filter(query);

    // First filter by tags
    let tag_filtered = filter_by_tags(hosts, &tags);

    if text_query.is_empty() {
        return tag_filtered;
    }

    // Then apply fuzzy search on remaining hosts
    let fuzzy_results = crate::search::fuzzy::fuzzy_search(hosts, &text_query);
    let fuzzy_indices: Vec<usize> = fuzzy_results.iter().map(|r| r.index).collect();

    // Intersection: hosts that match both tag filter and fuzzy search
    tag_filtered
        .into_iter()
        .filter(|i| fuzzy_indices.contains(i))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_hosts() -> Vec<SshHost> {
        vec![
            {
                let mut h = SshHost::new("prod-web".to_string());
                h.tags = vec!["prod".to_string(), "web".to_string()];
                h
            },
            {
                let mut h = SshHost::new("prod-db".to_string());
                h.tags = vec!["prod".to_string(), "db".to_string()];
                h
            },
            {
                let mut h = SshHost::new("staging-web".to_string());
                h.tags = vec!["staging".to_string(), "web".to_string()];
                h
            },
            {
                let mut h = SshHost::new("dev-api".to_string());
                h.tags = vec!["dev".to_string()];
                h
            },
        ]
    }

    #[test]
    fn test_parse_tag_filter_no_tags() {
        let (text, tags) = parse_tag_filter("search term");
        assert_eq!(text, "search term");
        assert!(tags.is_empty());
    }

    #[test]
    fn test_parse_tag_filter_single_tag() {
        let (text, tags) = parse_tag_filter("#prod");
        assert!(text.is_empty());
        assert_eq!(tags, vec!["prod"]);
    }

    #[test]
    fn test_parse_tag_filter_multiple_tags() {
        let (text, tags) = parse_tag_filter("#prod #web");
        assert!(text.is_empty());
        assert_eq!(tags, vec!["prod", "web"]);
    }

    #[test]
    fn test_parse_tag_filter_mixed() {
        let (text, tags) = parse_tag_filter("#prod db");
        assert_eq!(text, "db");
        assert_eq!(tags, vec!["prod"]);
    }

    #[test]
    fn test_filter_by_tags_empty() {
        let hosts = make_hosts();
        let result = filter_by_tags(&hosts, &[]);
        assert_eq!(result.len(), 4);
    }

    #[test]
    fn test_filter_by_single_tag() {
        let hosts = make_hosts();
        let result = filter_by_tags(&hosts, &["prod".to_string()]);
        assert_eq!(result.len(), 2);
        assert_eq!(hosts[result[0]].name, "prod-web");
        assert_eq!(hosts[result[1]].name, "prod-db");
    }

    #[test]
    fn test_filter_by_multiple_tags() {
        let hosts = make_hosts();
        let result = filter_by_tags(&hosts, &["prod".to_string(), "web".to_string()]);
        assert_eq!(result.len(), 1);
        assert_eq!(hosts[result[0]].name, "prod-web");
    }

    #[test]
    fn test_filter_no_match() {
        let hosts = make_hosts();
        let result = filter_by_tags(&hosts, &["nonexistent".to_string()]);
        assert!(result.is_empty());
    }

    #[test]
    fn test_combined_filter_tag_only() {
        let hosts = make_hosts();
        let result = combined_filter(&hosts, "#web");
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_combined_filter_text_only() {
        let hosts = make_hosts();
        let result = combined_filter(&hosts, "prod");
        assert!(!result.is_empty());
    }

    #[test]
    fn test_combined_filter_mixed() {
        let hosts = make_hosts();
        let result = combined_filter(&hosts, "#prod web");
        // Should match only prod-web (has tag:prod and name containing web)
        assert_eq!(result.len(), 1);
        assert_eq!(hosts[result[0]].name, "prod-web");
    }
}
