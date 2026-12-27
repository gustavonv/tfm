use tfm::{tea::steep, Maybe};

#[test]
fn a_second_infusion_inherits_the_first_interaction() {
    let mut leaves = Maybe::new(80);
    let first = steep(&mut leaves);
    let second = steep(&mut leaves);
    assert_eq!(
        (*first.evidence(), *second.evidence(), *leaves.evidence()),
        (40, 20, 20)
    );
    assert!(first.observe(|&x| x >= 30));
    assert!(!second.observe(|&x| x >= 30));
    assert!(second.observe(|&x| x >= 15));
}

#[test]
fn interaction_does_not_require_an_observer() {
    let mut leaves = Maybe::new(80);
    for _ in 0..3 {
        steep(&mut leaves);
    }
    assert_eq!(*leaves.evidence(), 10);
}

#[test]
fn observations_preserve_the_evidence() {
    let light = Maybe::new([20u8, 40, 60]);
    assert!(light.observe(|s| s[2] >= 50));
    assert!(!light.observe(|s| s.iter().all(|&x| x >= 50)));
    assert_eq!(light.evidence(), &[20, 40, 60]);
}

#[test]
fn extraction_conserves_units_even_at_integer_boundaries() {
    for initial in [0, 1, 2, 3, 79, 80, u32::MAX] {
        let mut leaves = Maybe::new(initial);
        let mut total = 0;
        for _ in 0..32 {
            let cup = steep(&mut leaves);
            total += *cup.evidence();
            assert_eq!(total + leaves.evidence(), initial);
        }
        assert_eq!(*leaves.evidence(), 0);
        assert_eq!(*steep(&mut leaves).evidence(), 0);
    }
}
