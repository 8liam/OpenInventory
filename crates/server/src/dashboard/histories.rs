use std::collections::BTreeSet;

use crate::db::ValueSnapshot;

/// Adds several accounts' value histories, each oldest first, into one series. Accounts snapshot
/// at different moments, so summing raw timestamps would zigzag as each one reports. Instead every
/// bucket that has a new snapshot sums each account's latest snapshot at or before the bucket's
/// end, carrying an account forward until it reports again.
pub fn merge_histories(series: &[Vec<ValueSnapshot>], bucket_ms: i64) -> Vec<ValueSnapshot> {
    let bucket_of = |snapshot: &ValueSnapshot| snapshot.taken_at.div_euclid(bucket_ms);
    let buckets: BTreeSet<i64> = series.iter().flatten().map(bucket_of).collect();
    // How many snapshots of each series the buckets so far cover.
    let mut covered = vec![0; series.len()];
    buckets
        .into_iter()
        .map(|bucket| {
            let mut sum = ValueSnapshot {
                taken_at: 0,
                total_value: 0.0,
                inventory_value: 0.0,
                storage_value: 0.0,
                item_count: 0,
            };
            for (snapshots, covered) in series.iter().zip(&mut covered) {
                for snapshot in &snapshots[*covered..] {
                    if bucket_of(snapshot) > bucket {
                        break;
                    }
                    *covered += 1;
                    if bucket_of(snapshot) == bucket {
                        sum.taken_at = sum.taken_at.max(snapshot.taken_at);
                    }
                }
                let Some(latest) = snapshots[..*covered].last() else {
                    continue;
                };
                sum.total_value += latest.total_value;
                sum.inventory_value += latest.inventory_value;
                sum.storage_value += latest.storage_value;
                sum.item_count += latest.item_count;
            }
            sum
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: i64 = 3_600_000;

    fn point(taken_at: i64, total_value: f64) -> ValueSnapshot {
        ValueSnapshot {
            taken_at,
            total_value,
            inventory_value: total_value / 2.0,
            storage_value: total_value / 2.0,
            item_count: 1,
        }
    }

    fn totals(merged: &[ValueSnapshot]) -> Vec<f64> {
        merged.iter().map(|snapshot| snapshot.total_value).collect()
    }

    #[test]
    fn each_account_is_carried_forward_instead_of_zigzagging_between_them() {
        // A reports at :10 each hour, B at :40; summing raw timestamps would swing 100, 40, 100.
        let a = [10, 11, 12].map(|hour| point(hour * HOUR + 10, 100.0));
        let b = [9, 10, 11].map(|hour| point(hour * HOUR + 40, 40.0));
        let merged = merge_histories(&[a.to_vec(), b.to_vec()], HOUR);
        assert_eq!(totals(&merged), [40.0, 140.0, 140.0, 140.0]);
        let last = merged[3];
        assert_eq!((last.taken_at, last.item_count), (12 * HOUR + 10, 2));
        assert_eq!(
            merged[1].taken_at,
            10 * HOUR + 40,
            "the later report of the hour"
        );
    }

    #[test]
    fn one_series_merges_to_itself_and_none_to_nothing() {
        let only = vec![point(HOUR, 5.0), point(3 * HOUR, 7.0)];
        assert_eq!(merge_histories(std::slice::from_ref(&only), HOUR), only);
        assert_eq!(merge_histories(&[], HOUR), []);
        assert_eq!(merge_histories(&[vec![], vec![]], HOUR), []);
    }

    #[test]
    fn an_account_that_starts_later_adds_to_the_total_from_then_on() {
        let early = [1, 2, 3].map(|hour| point(hour * HOUR, 10.0));
        let late = vec![point(3 * HOUR + 5, 90.0)];
        let merged = merge_histories(&[early.to_vec(), late], HOUR);
        assert_eq!(totals(&merged), [10.0, 10.0, 100.0]);
    }
}
