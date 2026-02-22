use std::collections::HashMap;

fn main() {
    let list = vec![1, 2, 3, 4, 5, 6, 2];
    let mode = get_mode(&list);
    let median = get_median(&list);

    println!("Mode: {mode}");
    println!("Median: {median}");

    let sentence = convert_to_pig_latin("hello friend, I am from planet neptune");
    println!("{sentence}");
}

fn get_mode(list : &[i32]) -> &i32 {
    let mut hash_list: HashMap<i32, u32> = HashMap::new();
    let mut mode: &i32 = &0;

    for i in list {
        let count = hash_list.entry(*i).or_insert(0);
        *count += 1;

        let count_cmpr = count.clone();
        let cur_mode_count = hash_list.get(&mode).unwrap_or(&count_cmpr);

        if *cur_mode_count <= count_cmpr {
            mode = i;
        }
    }
    
    mode
}

fn get_median(list : &[i32]) -> f32 {
    let mut sorted_list = Vec::from(list);
    sorted_list.sort();

    let halfway_point = sorted_list.len() / 2;
    if sorted_list.len() % 2 == 0 {
        return (sorted_list[halfway_point] + sorted_list[halfway_point - 1]) as f32 / 2.0
    }

    sorted_list[halfway_point] as f32
}

fn convert_to_pig_latin(words : &str) -> String {
    let mut new_string = String::new();

    let vowels= ['A', 'E', 'I', 'O', 'U', 'a', 'e', 'i', 'o', 'u'];
    
    let iter = words.split_whitespace();

    for word in iter {
        if vowels.contains(&word
            .chars()
            .next()
            .unwrap()) {
                new_string.push_str(&format!("{word}-hay"));
        }
        else {
            new_string = new_string + &word[1..] + "-" + &word[0..1] + "ay";
        }

        new_string.push(' ');
    }

    new_string
}