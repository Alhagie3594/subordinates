use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();
    
    let mut bosses = Vec::new();
    if n > 1 {
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        bosses = input.split_whitespace()
            .map(|x| x.parse::<usize>().unwrap())
            .collect();
    }
    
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
    
    for i in 1..=n {
        print!("{}", subordinates[i]);
        if i < n {
            print!(" ");
        }
    }
    println!();
}
