use std::fs::read_to_string;

fn read_words() -> (Vec<String>, Vec<String>) {
    let mut allowed = read_to_string("./words_allowed")
        .unwrap()
        .lines()
        .collect::<Vec<&str>>()
        .iter()
        .map(|&s| String::from(s))
        .collect::<Vec<_>>();
    let mut solutions = read_to_string("./words_solutions")
        .unwrap()
        .lines()
        .collect::<Vec<&str>>()
        .iter()
        .map(|&s| String::from(s))
        .collect::<Vec<_>>();
    allowed.sort_unstable();
    solutions.sort_unstable();
    return (allowed, solutions);
}

fn intify_word(word: &str) -> u32 {
    let mut re = 0;
    for char in word.as_bytes() {
        let shift = char - 96; // small a is 1, z is 26
        re |= 1 << shift;
    }
    return re;
}

fn main() {
    // load words
    let (strs_allowed, strs_solutions) = read_words();
    // intify words
    let ints_allowed = strs_allowed
        .iter()
        .map(|s| intify_word(s))
        .collect::<Vec<_>>();
    let ints_solutions = strs_solutions
        .iter()
        .map(|s| intify_word(s))
        .collect::<Vec<_>>();
    // loops upon loops

    for (i, (i_solution, s_solution)) in ints_solutions
        .iter()
        .zip(strs_solutions.iter())
        .enumerate()
        .skip_while(|(_, (_, s))| &**s != "vivid")
        .take(1)
    {
        println!("{i:05} solving {s_solution}");
        let i1_ints_allowed = ints_allowed
            .iter()
            .filter(|a| *a & i_solution == 0)
            .collect::<Vec<_>>();
        let i1_strs_allowed = strs_allowed
            .iter()
            .zip(ints_allowed.iter())
            .filter(|(_s, i)| *i & i_solution == 0)
            .map(|(s, _i)| s)
            .collect::<Vec<_>>();

        for (i1, (i1_allowed, s1_allowed)) in i1_ints_allowed
            .iter()
            .zip(i1_strs_allowed.iter())
            .enumerate()
        {
            let mut i1_mask = 0;
            if i1_mask & *i1_allowed != 0 {
                continue;
            }
            i1_mask |= **i1_allowed;
            eprintln!(
                "first guess: {s1_allowed}, which is guess {i1} of {}",
                i1_ints_allowed.len()
            );

            for (i2, (i2_allowed, s2_allowed)) in i1_ints_allowed
                .iter()
                .zip(i1_strs_allowed.iter())
                .enumerate()
                .skip(i1)
            {
                let mut i2_mask = i1_mask.clone();
                if i2_mask & *i2_allowed != 0 {
                    continue;
                }
                i2_mask |= **i2_allowed;
                for (i3, (i3_allowed, s3_allowed)) in i1_ints_allowed
                    .iter()
                    .zip(i1_strs_allowed.iter())
                    .enumerate()
                    .skip(i2)
                {
                    let mut i3_mask = i2_mask.clone();
                    if i3_mask & *i3_allowed != 0 {
                        continue;
                    }
                    i3_mask |= **i3_allowed;
                    for (i4, (i4_allowed, s4_allowed)) in i1_ints_allowed
                        .iter()
                        .zip(i1_strs_allowed.iter())
                        .enumerate()
                        .skip(i3)
                    {
                        let mut i4_mask = i3_mask.clone();
                        if i4_mask & *i4_allowed != 0 {
                            continue;
                        }
                        i4_mask |= **i4_allowed;
                        for (i5, (i5_allowed, s5_allowed)) in i1_ints_allowed
                            .iter()
                            .zip(i1_strs_allowed.iter())
                            .enumerate()
                            .skip(i4)
                        {
                            let mut i5_mask = i4_mask.clone();
                            if i5_mask & *i5_allowed != 0 {
                                continue;
                            }
                            i5_mask |= **i5_allowed;
                            for (i6, (i6_allowed, s6_allowed)) in i1_ints_allowed
                                .iter()
                                .zip(i1_strs_allowed.iter())
                                .enumerate()
                                .skip(i5)
                            {
                                if i5_mask & *i6_allowed != 0 {
                                    continue;
                                }
                                println!(
                                    "found solution for {s_solution} with the words {s1_allowed}, {s2_allowed}, {s3_allowed}, {s4_allowed}, {s5_allowed}, {s6_allowed}"
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}
