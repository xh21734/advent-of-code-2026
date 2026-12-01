use std::println;

pub fn main(raw_input: &str) {
    // println!("The starting position is {STARTING_POSITION}");

    let ids: Vec<&str> = raw_input.lines().collect();
    println!("IDs {ids:?}");

    // (id, count) pairs: store the count as a number, not a &str
    let mut id_count: Vec<(&str, i32)> = Vec::new();

    for id in ids {
        let id_first = id.get(0..3).unwrap_or("");

        let mut found = false;
        for entry in id_count.iter_mut() {
            if entry.0 == id_first {
                entry.1 += 1;
                found = true;
                break;
            }
        }
        // First time we've seen this ID, so add it with a count of 1
        if !found {
            id_count.push((id_first, 1));
        }
    }

    println!("ID counts {id_count:?}");

    let mut top_three: Vec<(&str, i32)> = Vec::new();

    for &entry in id_count.iter() {
        if top_three.get(0).map_or(true, |t| entry.1 > t.1) {
            top_three.insert(0, entry);
        } else if top_three.get(1).map_or(true, |t| entry.1 > t.1) {
            top_three.insert(1, entry);
        } else if top_three.get(2).map_or(true, |t| entry.1 > t.1) {
            top_three.insert(2, entry);
        }
        top_three.truncate(3);
    }

    println!("Top three {top_three:?}");

    let password: i32 = top_three[0].0.parse::<i32>().unwrap()
        * top_three[1].0.parse::<i32>().unwrap()
        * top_three[2].0.parse::<i32>().unwrap();

    println!("{password}")
    // println!("Part 1 Password:{count}");
}
