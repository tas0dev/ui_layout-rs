use ui_layout::*;

#[test]
fn intrinsic_measurement_does_not_reset_nested_grid_positions() {
    let cell = || {
        LayoutNode::with_children(
            Style::default(),
            [LayoutNode::new(Style {
                size: SizeStyle {
                    width: Length::Px(35.0).into(),
                    height: Length::Px(16.0).into(),
                    ..Default::default()
                },
                ..Default::default()
            })],
        )
    };
    let mut root = LayoutNode::with_children(
        Style {
            display: Display::parse("grid").unwrap(),
            grid_template_columns: vec![
                GridTrack::Breadth(Length::Px(50.0).into()),
                GridTrack::Flex(1.0),
            ],
            ..Default::default()
        },
        [cell(), cell(), cell(), cell()],
    );
    // Flex intrinsic sizing visits the grid through a chain of block children.
    for _ in 0..2 {
        root = LayoutNode::with_children(Style::default(), [root]);
    }
    for width in [
        Length::Percent(100.0).into(),
        LengthOrAuto::Auto,
        LengthOrAuto::Auto,
    ] {
        root = LayoutNode::with_children(
            Style {
                display: Display::parse("flex").unwrap(),
                size: SizeStyle {
                    width,
                    ..Default::default()
                },
                ..Default::default()
            },
            [root],
        );
    }
    for width in [800.0, 800.0, 790.0] {
        LayoutEngine::layout(&mut root, width, 600.0);
        let mut grid = &root;
        for _ in 0..5 {
            grid = grid.children[0].node().unwrap();
        }
        let second = grid.children[1]
            .node()
            .unwrap()
            .layout_box
            .iter()
            .next()
            .unwrap();
        assert_eq!(second.border_box.x, 50.0);
        let next_row = grid.children[2]
            .node()
            .unwrap()
            .layout_box
            .iter()
            .next()
            .unwrap();
        assert_eq!(next_row.border_box.y, 16.0);
    }
}
