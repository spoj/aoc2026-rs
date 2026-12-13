use std::collections::HashMap;

use itertools::Itertools;

fn d1p1() {
    let x = include_str!("d1_input.txt")
        .lines()
        .map(|l| l.parse::<usize>().unwrap())
        .fold(Default::default(), |mut acc: HashMap<usize, usize>, x| {
            let ent = acc.entry(x).or_default();
            *ent += 1;
            acc
        });
    let mut x = x.iter().collect_vec();
    x.sort_by_key(|x| x.1);
    x.reverse();
    let ans: usize = x.iter().take(3).map(|x| *(x.0)).product();
    println!("{ans}");
}
fn d1p2() {
    let x = include_str!("d1_input.txt")
        .lines()
        .map(|l| l.parse::<usize>().unwrap())
        .fold(Default::default(), |mut acc: HashMap<usize, usize>, x| {
            let ent = acc.entry(x).or_default();
            *ent += 1;
            acc
        });
    let mut x = x.iter().collect_vec();
    x.sort_by_key(|x| x.1);
    let ans: usize = x.iter().take(3).map(|x| *(x.0)).product();
    println!("{ans}");
}

fn d2p1() {
    fn d(a: u8, b: u8) -> usize {
        let rep = b"roygbv";
        let a = rep.iter().position(|x| *x == a).unwrap();
        let b = rep.iter().position(|x| *x == b).unwrap();
        if b > a { b - a } else { b + 6 - a }
    }

    let input = include_bytes!("d2_input.txt");
    let x: usize = input
        .iter()
        .scan(b'r', |state, x| {
            let prev = *state;
            *state = *x;
            Some((prev, *x))
        })
        .map(|(a, b)| d(a, b))
        .sum();
    dbg!(&x);
}
fn d2p2() {
    let input = include_bytes!("d2_input.txt");
    let sub_all: usize = 5;
    dbg!(&sub_all);
    let ans = input.len() * 6 - sub_all;
    println!("{ans}");
}

fn main() {
    d1p1();
    d1p2();
    d2p1();
    d2p2();
}
