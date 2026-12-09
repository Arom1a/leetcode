pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
    use std::collections::{HashMap, HashSet};
    fn cmp(s: &str, sub: &str, map: &HashMap<char, HashSet<char>>) -> bool {
        for (c_sub, c_s) in sub.chars().zip(s.chars()) {
            if c_sub == c_s {
                continue;
            }
            match map.get(&c_sub) {
                None => {
                    return false;
                }
                Some(hs) => {
                    if !hs.contains(&c_s) {
                        return false;
                    }
                }
            }
        }
        true
    }

    let mut map: HashMap<char, HashSet<char>> = HashMap::new();
    for v in mappings {
        let old = v[0];
        let new = v[1];

        map.entry(old).or_default().insert(new);
    }

    for n in 0..=(s.len() - sub.len()) {
        if cmp(&s[n..(n + sub.len())], &sub, &map) {
            return true;
        }
    }
    false
}

fn main() {
    let s: String = "fool3e7bar".to_string();
    let sub: String = "leet".to_string();
    let mappings: Vec<Vec<char>> = vec![vec!['e', '3'], vec!['t', '7'], vec!['t', '8']];
    assert_eq!(match_replacement(s, sub, mappings), true);
    let s: String = "fooleetbar".to_string();
    let sub: String = "f00l".to_string();
    let mappings: Vec<Vec<char>> = vec![vec!['o', '0']];
    assert_eq!(match_replacement(s, sub, mappings), false);
    let s: String = "Fool33tbaR".to_string();
    let sub: String = "leetd".to_string();
    let mappings: Vec<Vec<char>> = vec![
        vec!['e', '3'],
        vec!['t', '7'],
        vec!['t', '8'],
        vec!['d', 'b'],
        vec!['p', 'b'],
    ];
    assert_eq!(match_replacement(s, sub, mappings), true);
    println!("All tests passed!");
}
