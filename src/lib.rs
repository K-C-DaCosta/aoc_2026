use std::collections::HashMap;

pub fn sorted_frequency_list_ascending(input_list: &[i32]) -> Vec<(i32, i32)> {
    let mut frequency_list = HashMap::<i32, i32>::new();
    for &key in input_list {
        frequency_list
            .entry(key)
            .and_modify(|val| *val += 1)
            .or_insert(0);
    }
    let mut id_freq_list = frequency_list
        .iter()
        .map(|(&val, &freq)| (val, freq))
        .collect::<Vec<_>>();
    id_freq_list.sort_by_key(|(_, freq)| *freq);
    id_freq_list
}

