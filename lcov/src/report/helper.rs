use std::collections::{BTreeMap, btree_map::Entry};

use crate::report::{MergeError, MergeOptions, MergeValue};

pub(super) fn add_u64_opt(
    a: Option<u64>,
    b: Option<u64>,
    options: &MergeOptions,
) -> Result<Option<u64>, ()> {
    match (a, b) {
        (Some(a), Some(b)) => Ok(Some(add_u64(a, b, options)?)),
        (Some(a), None) => Ok(Some(a)),
        (None, b) => Ok(b),
    }
}

pub(super) fn add_u64(a: u64, b: u64, options: &MergeOptions) -> Result<u64, ()> {
    if options.saturate_on_overflow {
        Ok(u64::saturating_add(a, b))
    } else {
        u64::checked_add(a, b).ok_or(())
    }
}

pub(super) fn merge_entry<K, V>(
    map: &mut BTreeMap<K, V>,
    key: K,
    value: V,
    options: &MergeOptions,
) -> Result<(), MergeError>
where
    K: Ord,
    V: MergeValue,
{
    match map.entry(key) {
        Entry::Vacant(e) => {
            e.insert(value);
        }
        Entry::Occupied(mut e) => {
            e.get_mut().merge_value(value, options)?;
        }
    }
    Ok(())
}
