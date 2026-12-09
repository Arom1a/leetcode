pub fn generate_parenthesis(n: i32) -> Vec<String> {
    let mut ans = vec![];

    fn dfs(l: usize, r: usize, curr: String, ans: &mut Vec<String>) {
        if l == 0 && r == 0 {
            ans.push(curr);
            return;
        }

        if r > 0 {
            dfs(l + 1, r - 1, curr.clone() + "(", ans);
        }
        if l > 0 {
            dfs(l - 1, r, curr.clone() + ")", ans);
        }
    }

    dfs(0, n as _, "".to_string(), &mut ans);

    ans.sort();
    ans
}

fn main() {
    assert_eq!(
        generate_parenthesis(3),
        vec!["((()))", "(()())", "(())()", "()(())", "()()()"]
    );
    assert_eq!(generate_parenthesis(1), vec!["()"]);
    println!("All tests passed!");
}
