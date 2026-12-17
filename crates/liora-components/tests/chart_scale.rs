use liora_components::{ScaleBand, ScaleLinear, ScalePoint};

#[test]
fn linear_scale_covers_negative_flat_zero_range_and_nonfinite_inputs() {
    let negative = ScaleLinear::new((-20.0, -10.0), (0.0, 100.0));
    assert_eq!(
        negative.ticks(3),
        vec![(-20.0, 0.0), (-15.0, 50.0), (-10.0, 100.0)]
    );
    assert_eq!(negative.tick(f64::NAN), 0.0);
    assert_eq!(negative.tick(f64::INFINITY), 0.0);
    assert_eq!(negative.tick(f64::NEG_INFINITY), 0.0);

    let flat = ScaleLinear::new((7.0, 7.0), (20.0, 120.0));
    assert_eq!(flat.tick(7.0), 20.0);
    assert_eq!(flat.tick(-100.0), 20.0);
    assert_eq!(flat.ticks(3), vec![(7.0, 20.0), (7.0, 20.0), (7.0, 20.0)]);

    let zero_range = ScaleLinear::new((0.0, 10.0), (50.0, 50.0));
    assert_eq!(zero_range.tick(0.0), 50.0);
    assert_eq!(zero_range.tick(5.0), 50.0);
    assert_eq!(zero_range.tick(10.0), 50.0);
    assert!(
        zero_range
            .ticks(4)
            .iter()
            .all(|(_, position)| *position == 50.0)
    );

    let minimum_ticks = ScaleLinear::new((0.0, 100.0), (0.0, 50.0));
    let expected = vec![(0.0, 0.0), (100.0, 50.0)];
    assert_eq!(minimum_ticks.ticks(0), expected);
    assert_eq!(minimum_ticks.ticks(1), expected);
}

#[test]
fn point_scale_covers_empty_reversed_and_zero_length_ranges() {
    let empty = ScalePoint::new(Vec::new(), (0.0, 100.0));
    assert_eq!(empty.tick_index(0), None);
    assert_eq!(empty.tick(&"A".into()), None);
    assert_eq!(ScalePoint::from_len(0, (0.0, 100.0)).tick_index(0), None);

    let reversed = ScalePoint::new(vec!["A".into(), "B".into(), "C".into()], (100.0, 0.0));
    assert_eq!(reversed.tick_index(0), Some(100.0));
    assert_eq!(reversed.tick_index(1), Some(50.0));
    assert_eq!(reversed.tick_index(2), Some(0.0));
    assert_eq!(reversed.tick_index(3), None);
    assert_eq!(reversed.tick(&"B".into()), Some(50.0));

    let zero_range = ScalePoint::new(vec!["A".into(), "B".into(), "C".into()], (30.0, 30.0));
    assert_eq!(zero_range.tick_index(0), Some(30.0));
    assert_eq!(zero_range.tick_index(1), Some(30.0));
    assert_eq!(zero_range.tick_index(2), Some(30.0));
    assert_eq!(zero_range.tick_index(3), None);
    assert_eq!(zero_range.tick(&"C".into()), Some(30.0));
}

#[test]
fn band_scale_covers_empty_zero_range_padding_bounds_and_band_geometry() {
    let empty = ScaleBand::new(Vec::new(), (0.0, 100.0));
    assert_eq!(empty.step(), 0.0);
    assert_eq!(empty.band_width(), 0.0);
    assert_eq!(empty.tick_index(0), None);

    let scale = ScaleBand::new(
        vec!["A".into(), "B".into(), "C".into(), "D".into()],
        (0.0, 100.0),
    )
    .padding_inner(0.5)
    .padding_outer(0.25);
    assert_eq!(scale.step(), 25.0);
    assert_eq!(scale.band_width(), 12.5);
    assert_eq!(scale.tick_index(0), Some(6.25));
    assert_eq!(scale.tick_index(1), Some(31.25));
    assert_eq!(scale.tick_index(2), Some(56.25));
    assert_eq!(scale.tick_index(3), Some(81.25));
    assert_eq!(scale.tick_index(4), None);

    let base = ScaleBand::new(vec!["A".into(), "B".into()], (0.0, 120.0));
    assert_eq!(
        base.clone().padding_inner(-1.0),
        base.clone().padding_inner(0.0)
    );
    assert_eq!(
        base.clone().padding_inner(2.0),
        base.clone().padding_inner(0.95)
    );
    assert_eq!(base.clone().padding_outer(-5.0), base.padding_outer(0.0));

    let zero_range = ScaleBand::new(vec!["A".into(), "B".into()], (40.0, 40.0));
    assert_eq!(zero_range.step(), 0.0);
    assert_eq!(zero_range.band_width(), 0.0);
    assert_eq!(zero_range.tick_index(0), Some(40.0));
    assert_eq!(zero_range.tick_index(1), Some(40.0));
    assert_eq!(zero_range.tick_index(2), None);
}
