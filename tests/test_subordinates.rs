#[test]
fn test_example() {
    let n = 5;
    let bosses = vec![1, 1, 2, 3];
    
    let mut children = vec![Vec::new(); n + 1];
    for (i, &boss) in bosses.iter().enumerate() {
        let employee = i + 2;
        children[boss].push(employee);
    }
    
    let mut subordinates = vec![0; n + 1];
    
    fn dfs(u: usize, children: &Vec<Vec<usize>>, sub: &mut Vec<usize>) -> usize {
        let mut total = 0;
        for &v in &children[u] {
            total += 1 + dfs(v, children, sub);
        }
        sub[u] = total;
        total
    }
    
    dfs(1, &children, &mut subordinates);
    
    assert_eq!(subordinates[1], 4);
    assert_eq!(subordinates[2], 1);
    assert_eq!(subordinates[3], 1);
    assert_eq!(subordinates[4], 0);
    assert_eq!(subordinates[5], 0);
}
