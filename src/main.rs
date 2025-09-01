 use std::fs::read_to_string;

 fn read_words() -> (Vec<String>, Vec<String>) {
     let mut allowed = read_to_string("./words_allowed")
         .unwrap()
         .lines()
         .collect::<Vec<&str>>()
         .iter()
         .map(|&s| String::from(s))
         .collect::<Vec<_>>();
     let mut solutions = read_to_string("./words_allowed")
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

 #[inline(always)]
 fn violates_rules(mask: &mut u32, guess: u32, solution: u32) -> bool {
     if guess & *mask > 0 {
         return true; // guess and previous guesses have a common letter
     }
     *mask |= guess;
     if solution & *mask > 0 {
         return true; // guess and solution have a common letter
     }
     return false;
 }

fn one_more_loop(solution: u32, previous_guesses: u32, remaining_loop_count: u32, remaining_useful_words: Vec<u32>) {
    if remaining_loop_count == -1 {
        return;
    }
    if remaining_loop_count == 0 {
        println!("found solution: // TODO: what?");
        return;
    }

    for guess in remaining_useful_words {
        if guess & previous_guesses != 0 {
            continue;
        }

        one_more_loop(solution, previous_guesses | guess, remaining_loop_count - 1, remaining_useful_words.iter().filter(|g| g & guess != 0).collect());
    }
    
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

         for (i1, (i1_allowed, s1_allowed)) in
             ints_allowed.iter().zip(strs_allowed.iter()).enumerate()
         {
             let mut i1_mask = 0;
             if violates_rules(&mut i1_mask, *i1_allowed, *i_solution) {
                 continue;
             }
             eprintln!(
                 "first guess: {s1_allowed}, which is guess {i1} of {}",
                 ints_allowed.len()
             );

             for (i2, (i2_allowed, s2_allowed)) in ints_allowed
                 .iter()
                 .zip(strs_allowed.iter())
                 .enumerate()
                 .skip(i1)
             {
                 let mut i2_mask = i1_mask.clone();
                 if violates_rules(&mut i2_mask, *i2_allowed, *i_solution) {
                     continue;
                 }
                 for (i3, (i3_allowed, s3_allowed)) in ints_allowed
                     .iter()
                     .zip(strs_allowed.iter())
                     .enumerate()
                     .skip(i2)
                 {
                     let mut i3_mask = i2_mask.clone();
                     if violates_rules(&mut i3_mask, *i3_allowed, *i_solution) {
                         continue;
                     }
                     for (i4, (i4_allowed, s4_allowed)) in ints_allowed
                         .iter()
                         .zip(strs_allowed.iter())
                         .enumerate()
                         .skip(i3)
                     {
                         let mut i4_mask = i3_mask.clone();
                         if violates_rules(&mut i4_mask, *i4_allowed, *i_solution) {
                             continue;
                         }
                         for (i5, (i5_allowed, s5_allowed)) in ints_allowed
                             .iter()
                             .zip(strs_allowed.iter())
                             .enumerate()
                             .skip(i4)
                         {
                             let mut i5_mask = i4_mask.clone();
                             if violates_rules(&mut i5_mask, *i5_allowed, *i_solution) {
                                 continue;
                             }
                             for (i6, (i6_allowed, s6_allowed)) in ints_allowed
                                 .iter()
                                 .zip(strs_allowed.iter())
                                 .enumerate()
                                 .skip(i5)
                             {
                                 let mut i6_mask = i5_mask.clone();
                                 if violates_rules(&mut i6_mask, *i6_allowed, *i_solution) {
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


//
/// // use ocl::{Buffer, ProQue};
// use std::fs::read_to_string;

// fn read_words() -> (Vec<String>, Vec<String>) {
//     let mut allowed = read_to_string("./words_allowed")
//         .expect("cannot read words_allowed")
//         .lines()
//         .map(|s| s.to_string())
//         .collect::<Vec<_>>();
//     let mut solutions = read_to_string("./words_allowed")
//         .expect("cannot read words_allowed")
//         .lines()
//         .map(|s| s.to_string())
//         .collect::<Vec<_>>();
//     allowed.sort_unstable();
//     solutions.sort_unstable();
//     (allowed, solutions)
// }

// fn intify_word(word: &str) -> u32 {
//     // bit 1..26 used (we keep same style as your code)
//     let mut re: u32 = 0;
//     for &b in word.as_bytes() {
//         let shift = (b - b'a' + 1) as u32; // 'a' -> 1
//         re |= 1u32 << shift;
//     }
//     re
// }

// fn main() -> ocl::Result<()> {
//     let (strs_allowed, strs_solutions) = read_words();

//     let ints_allowed: Vec<u32> = strs_allowed.iter().map(|s| intify_word(s)).collect();
//     let ints_solutions: Vec<u32> = strs_solutions.iter().map(|s| intify_word(s)).collect();

//     // OpenCL kernel: checks candidate masks in parallel against mask_so_far.
//     let src = r#"
//     __kernel void check_candidates(
//         __global const uint* masks,
//         const uint mask_so_far,
//         const uint solution_mask,
//         const uint start_index,
//         __global uint* out_flags,
//         const int N)
//     {
//         int gid = get_global_id(0);
//         int idx = gid + (int)start_index;
//         if (idx < N) {
//             uint m = masks[idx];
//             // must be disjoint with mask_so_far and with solution_mask (kept for safety)
//             out_flags[gid] = ((m & mask_so_far) == 0u && (m & solution_mask) == 0u) ? 1u : 0u;
//         }
//     }"#;

//     let pro_que = ProQue::builder().src(src).build()?;

//     // We will recreate/provide buffers per-solution, but reuse them across kernels for that solution.
//     for (i_solution, s_solution) in ints_solutions
//         .iter()
//         .zip(strs_solutions.iter())
//         .skip_while(|(_, s)| &**s != "vivid")
//         .take(1)
//     {
//         println!("Solving for solution: {s_solution}");

//         let solution_mask = *i_solution;

//         // Pre-filter allowed words to those that do NOT overlap the solution,
//         // because any word that shares a letter with the solution is invalid.
//         let mut filt_words: Vec<String> = Vec::new();
//         let mut filt_masks: Vec<u32> = Vec::new();
//         for (mask, word) in ints_allowed.iter().zip(strs_allowed.iter()) {
//             if (mask & solution_mask) == 0 {
//                 filt_masks.push(*mask);
//                 filt_words.push(word.clone());
//             }
//         }

//         let n = filt_masks.len();
//         if n < 6 {
//             println!("Not enough candidate words for solution {s_solution}, skipping.");
//             continue;
//         }

//         // Create buffers once per-solution
//         let buffer_masks = Buffer::<u32>::builder()
//             .queue(pro_que.queue().clone())
//             .flags(ocl::flags::MEM_READ_ONLY)
//             .len(n)
//             .copy_host_slice(&filt_masks)
//             .build()?;

//         // Out flags buffer (we'll only read the prefix we need)
//         let buffer_out = Buffer::<u32>::builder()
//             .queue(pro_que.queue().clone())
//             .flags(ocl::flags::MEM_WRITE_ONLY)
//             .len(n) // max
//             .build()?;

//         // Build kernel
//         let kernel = pro_que
//             .kernel_builder("check_candidates")
//             .arg(&buffer_masks)
//             .arg_named("mask_so_far", 0u32) // placeholder; will set each launch
//             .arg_named("solution_mask", solution_mask)
//             .arg_named("start_index", 0u32)
//             .arg(&buffer_out)
//             .arg(n as i32)
//             .build()?;

//         // 5 nested loops on CPU. For each partial combination, submit GPU to test all remaining i6.
//         for i1 in 0..n {
//             let m1 = filt_masks[i1];
//             let mut mask1 = m1;
//             for i2 in (i1 + 1)..n {
//                 let m2 = filt_masks[i2];
//                 if (m2 & mask1) != 0 {
//                     continue;
//                 }
//                 let mut mask2 = mask1 | m2;
//                 for i3 in (i2 + 1)..n {
//                     let m3 = filt_masks[i3];
//                     if (m3 & mask2) != 0 {
//                         continue;
//                     }
//                     let mut mask3 = mask2 | m3;
//                     for i4 in (i3 + 1)..n {
//                         let m4 = filt_masks[i4];
//                         if (m4 & mask3) != 0 {
//                             continue;
//                         }
//                         let mut mask4 = mask3 | m4;
//                         for i5 in (i4 + 1)..n {
//                             let m5 = filt_masks[i5];
//                             if (m5 & mask4) != 0 {
//                                 continue;
//                             }
//                             let mask5 = mask4 | m5;

//                             // Now check all i6 in parallel on GPU from start = i5+1 .. n-1
//                             let start_index = (i5 + 1) as u32;
//                             if start_index as usize >= n {
//                                 continue;
//                             }
//                             let len = n - (i5 + 1);

//                             // set kernel args that change per-launch
//                             kernel.set_arg(1, mask5)?; // mask_so_far
//                             kernel.set_arg(2, solution_mask)?;
//                             kernel.set_arg(3, start_index)?;
//                             kernel.set_arg(5, n as i32)?; // N

//                             unsafe {
//                                 // Launch with global size = len (one work item per candidate)
//                                 kernel.cmd().global_work_size(len).enq()?;
//                             }
//                             pro_que.queue().finish()?;

//                             // read back only len elements
//                             let mut flags = vec![0u32; len];
//                             buffer_out.read(&mut flags).offset(0).enq()?; // read first len entries
//                             pro_que.queue().finish()?;

//                             for (offset, &f) in flags.iter().enumerate() {
//                                 if f != 0 {
//                                     let i6 = (start_index as usize) + offset;
//                                     println!(
//                                         "found solution for {s_solution} with the words {}, {}, {}, {}, {}, {}",
//                                         filt_words[i1],
//                                         filt_words[i2],
//                                         filt_words[i3],
//                                         filt_words[i4],
//                                         filt_words[i5],
//                                         filt_words[i6]
//                                     );
//                                 }
//                             }
//                         } // i5
//                     } // i4
//                 } // i3
//             } // i2
//         } // i1

//         // Done with this solution; go to next solution (or break if you want only the first)
//     } // for each solution

//     Ok(())
// }
