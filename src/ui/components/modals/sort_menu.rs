//! Sort menu helper (rendered via help_bar in Pending mode).

use crate::app::state::SortOrder;
use crate::ssh::host::SshHost;
use crate::storage::models::ConnectionRecord;

/// Sort hosts based on the given sort order.
pub fn sort_hosts(
    hosts: &[SshHost],
    order: &SortOrder,
    history: &[ConnectionRecord],
) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..hosts.len()).collect();

    match order {
        SortOrder::Recent => {
            indices.sort_by(|a, b| {
                let a_time = find_last_connected(&hosts[*a].name, history);
                let b_time = find_last_connected(&hosts[*b].name, history);
                b_time.cmp(&a_time)
            });
        }
        SortOrder::RecentReverse => {
            indices.sort_by(|a, b| {
                let a_time = find_last_connected(&hosts[*a].name, history);
                let b_time = find_last_connected(&hosts[*b].name, history);
                a_time.cmp(&b_time)
            });
        }
        SortOrder::Alphabetical => {
            indices.sort_by(|a, b| hosts[*a].name.cmp(&hosts[*b].name));
        }
        SortOrder::AlphabeticalReverse => {
            indices.sort_by(|a, b| hosts[*b].name.cmp(&hosts[*a].name));
        }
        SortOrder::Frequency => {
            indices.sort_by(|a, b| {
                let a_count = find_connection_count(&hosts[*a].name, history);
                let b_count = find_connection_count(&hosts[*b].name, history);
                b_count.cmp(&a_count)
            });
        }
        SortOrder::FrequencyReverse => {
            indices.sort_by(|a, b| {
                let a_count = find_connection_count(&hosts[*a].name, history);
                let b_count = find_connection_count(&hosts[*b].name, history);
                a_count.cmp(&b_count)
            });
        }
    }

    indices
}

fn find_last_connected(host_name: &str, history: &[ConnectionRecord]) -> i64 {
    history
        .iter()
        .find(|r| r.host_name == host_name)
        .map(|r| r.last_connected_at)
        .unwrap_or(0)
}

fn find_connection_count(host_name: &str, history: &[ConnectionRecord]) -> i64 {
    history
        .iter()
        .find(|r| r.host_name == host_name)
        .map(|r| r.connection_count)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_hosts() -> Vec<SshHost> {
        vec![
            SshHost::new("charlie".to_string()),
            SshHost::new("alpha".to_string()),
            SshHost::new("bravo".to_string()),
        ]
    }

    fn make_history() -> Vec<ConnectionRecord> {
        vec![
            ConnectionRecord {
                id: 1,
                host_name: "alpha".to_string(),
                last_connected_at: 100,
                connection_count: 5,
                created_at: 50,
            },
            ConnectionRecord {
                id: 2,
                host_name: "bravo".to_string(),
                last_connected_at: 300,
                connection_count: 2,
                created_at: 100,
            },
            ConnectionRecord {
                id: 3,
                host_name: "charlie".to_string(),
                last_connected_at: 200,
                connection_count: 10,
                created_at: 75,
            },
        ]
    }

    #[test]
    fn test_sort_alphabetical() {
        let hosts = make_hosts();
        let indices = sort_hosts(&hosts, &SortOrder::Alphabetical, &[]);
        assert_eq!(hosts[indices[0]].name, "alpha");
        assert_eq!(hosts[indices[1]].name, "bravo");
        assert_eq!(hosts[indices[2]].name, "charlie");
    }

    #[test]
    fn test_sort_alphabetical_reverse() {
        let hosts = make_hosts();
        let indices = sort_hosts(&hosts, &SortOrder::AlphabeticalReverse, &[]);
        assert_eq!(hosts[indices[0]].name, "charlie");
        assert_eq!(hosts[indices[1]].name, "bravo");
        assert_eq!(hosts[indices[2]].name, "alpha");
    }

    #[test]
    fn test_sort_recent() {
        let hosts = make_hosts();
        let history = make_history();
        let indices = sort_hosts(&hosts, &SortOrder::Recent, &history);
        assert_eq!(hosts[indices[0]].name, "bravo"); // 300
        assert_eq!(hosts[indices[1]].name, "charlie"); // 200
        assert_eq!(hosts[indices[2]].name, "alpha"); // 100
    }

    #[test]
    fn test_sort_recent_reverse() {
        let hosts = make_hosts();
        let history = make_history();
        let indices = sort_hosts(&hosts, &SortOrder::RecentReverse, &history);
        assert_eq!(hosts[indices[0]].name, "alpha"); // 100
    }

    #[test]
    fn test_sort_frequency() {
        let hosts = make_hosts();
        let history = make_history();
        let indices = sort_hosts(&hosts, &SortOrder::Frequency, &history);
        assert_eq!(hosts[indices[0]].name, "charlie"); // 10
        assert_eq!(hosts[indices[1]].name, "alpha"); // 5
        assert_eq!(hosts[indices[2]].name, "bravo"); // 2
    }

    #[test]
    fn test_sort_frequency_reverse() {
        let hosts = make_hosts();
        let history = make_history();
        let indices = sort_hosts(&hosts, &SortOrder::FrequencyReverse, &history);
        assert_eq!(hosts[indices[0]].name, "bravo"); // 2
    }

    #[test]
    fn test_sort_no_history() {
        let hosts = make_hosts();
        let indices = sort_hosts(&hosts, &SortOrder::Recent, &[]);
        // All have 0 last_connected_at, order should be stable
        assert_eq!(indices.len(), 3);
    }
}
