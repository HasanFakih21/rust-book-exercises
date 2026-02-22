use std::collections::HashMap;

fn main() {
    let list = vec![0, 2, 3, 1, 2, 2, 4, 5, 6, 7, 7, 8, 8, 6, 7, 7, 7, 7];
    let mode = get_mode(&list);

    println!("{mode}");
}

fn get_mode(list : &Vec<usize>) -> usize {
    let mut hash_list:HashMap<usize, usize>  = HashMap::new();
    let mut mode = 0;
    for i in list {
        let count = hash_list.entry(*i).or_insert(0);
        *count += 1;
    }

    for (i, j) in hash_list {
        if mode <= j {
            mode = i;
        }
    } 

    mode
}