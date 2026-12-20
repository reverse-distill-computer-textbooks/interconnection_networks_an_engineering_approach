fn all_reduce(input: &[i64]) -> Option<Vec<Vec<i64>>> {
    if !input.len().is_power_of_two() {
        return None;
    }
    let mut values = input.to_vec();
    let mut stages = Vec::new();
    let mut bit = 1;
    while bit < values.len() {
        values = values.iter().enumerate().map(|(i, x)| x + values[i ^ bit]).collect();
        stages.push(values.clone());
        bit *= 2;
    }
    Some(stages)
}

fn main() {
    let (mut cases, mut rounds) = (0, 0);
    for k in 0..6 {
        let n = 1_i64 << k;
        for salt in 0..41 {
            let xs: Vec<i64> = (0..n).map(|i| (i*i + 7*salt*i + salt) % 31 - 15).collect();
            for (level, row) in all_reduce(&xs).unwrap().iter().enumerate() {
                let width = 1 << (level + 1);
                assert_eq!(row.len(), xs.len());
                for (i, &total) in row.iter().enumerate() {
                    let lo = i / width * width;
                    assert_eq!(total, xs[lo..lo+width].iter().sum::<i64>());
                }
                rounds += 1;
            }
            cases += 1;
        }
    }
    for size in [0, 3, 6] {
        assert!(all_reduce(&vec![0; size]).is_none());
    }
    let result = all_reduce(&[3, -1, 8, 2]).unwrap().last().unwrap()[0];
    println!("collective fixtures={cases} phases={rounds} example_total={result}");
}
