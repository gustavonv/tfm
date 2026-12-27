//! Offline replay of the first three reported timestamps for unit 951816951.
//! AllenSDK EcephysSession, output 21.
//! https://allensdk.readthedocs.io/en/latest/_static/examples/nb/ecephys_session.html
//! Nanoseconds preserve the published decimal digits. The cutoff is illustrative.
#![forbid(unsafe_code)]

use tfm::Maybe;

const TIMES_NS: [u64; 3] = [3_813_284_010, 4_203_017_990, 4_301_518_160];

fn intervals([a, b, c]: [u64; 3]) -> Option<Maybe<[u64; 2]>> {
    if a < b && b < c {
        Some(Maybe::new([b - a, c - b]))
    } else {
        None
    }
}

fn main() {
    let gaps = intervals(TIMES_NS).expect("ordered timestamps");
    let [a, b] = *gaps.evidence();
    println!("Allen Institute | unit 951816951 | recorded intervals");
    println!("{:.5} ms, {:.5} ms", a as f64 / 1e6, b as f64 / 1e6);
    println!(
        "Both below 200 ms? {}",
        gaps.observe(|g| g.iter().all(|&x| x < 200_000_000))
    );
    println!(
        "Either below 200 ms? {}",
        gaps.observe(|g| g.iter().any(|&x| x < 200_000_000))
    );
}

#[test]
fn published_intervals_and_invalid_input() {
    let gaps = intervals(TIMES_NS).unwrap();
    assert_eq!(gaps.evidence(), &[389_733_980, 98_500_170]);
    assert!(intervals([2, 1, 3]).is_none());
    assert!(intervals([2, 2, 3]).is_none());
}
