mod shading {
    use krilla::num::NormalizedF32;
    use krilla::page::Page;
    use krilla::paint::{Fill, LinearGradient, RadialGradient, SpreadMethod, SweepGradient};
    use krilla::surface::Surface;
    use krilla_macros::{snapshot, visreg};

    use crate::{
        rect_to_path, stops_with_1_solid, stops_with_2_solid_1, stops_with_3_luma,
        stops_with_3_solid_1,
    };

    #[visreg(all)]
    fn pattern_linear_gradient_pad(surface: &mut Surface) {
        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let gradient = LinearGradient {
            x1: 50.0,
            y1: 0.0,
            x2: 150.0,
            y2: 0.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Pad,
            stops: stops_with_2_solid_1(),
            anti_alias: false,
        };

        surface.set_fill(Some(Fill {
            paint: gradient.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&path);
    }

    #[visreg(all)]
    fn pattern_linear_gradient_repeat(surface: &mut Surface) {
        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let gradient = LinearGradient {
            x1: 50.0,
            y1: 0.0,
            x2: 150.0,
            y2: 0.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Repeat,
            stops: stops_with_2_solid_1(),
            anti_alias: false,
        };

        surface.set_fill(Some(Fill {
            paint: gradient.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&path);
    }

    #[visreg(all)]
    fn pattern_sweep_gradient_pad(surface: &mut Surface) {
        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let gradient = SweepGradient {
            cx: 100.0,
            cy: 100.0,
            start_angle: 0.0,
            end_angle: 90.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Pad,
            stops: stops_with_2_solid_1(),
            anti_alias: false,
        };

        surface.set_fill(Some(Fill {
            paint: gradient.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&path);
    }

    #[visreg(all)]
    fn pattern_sweep_gradient_repeat(surface: &mut Surface) {
        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let gradient = SweepGradient {
            cx: 100.0,
            cy: 100.0,
            start_angle: 0.0,
            end_angle: 90.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Repeat,
            stops: stops_with_2_solid_1(),
            anti_alias: false,
        };

        surface.set_fill(Some(Fill {
            paint: gradient.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&path);
    }

    #[visreg(all)]
    fn pattern_radial_gradient_pad(surface: &mut Surface) {
        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let gradient = RadialGradient {
            cx: 100.0,
            cy: 100.0,
            cr: 30.0,
            fx: 120.0,
            fy: 120.0,
            fr: 60.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Pad,
            stops: stops_with_3_solid_1(),
            anti_alias: false,
        };

        surface.set_fill(Some(Fill {
            paint: gradient.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&path);
    }

    // Should be turned into a solid color.
    #[snapshot]
    fn pattern_gradient_single_stop(page: &mut Page) {
        let mut surface = page.surface();

        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let gradient = RadialGradient {
            cx: 100.0,
            cy: 100.0,
            cr: 30.0,
            fx: 120.0,
            fy: 120.0,
            fr: 60.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Pad,
            stops: stops_with_1_solid(),
            anti_alias: false,
        };

        surface.set_fill(Some(Fill {
            paint: gradient.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&path);
    }

    #[snapshot]
    fn pattern_luma_stops(page: &mut Page) {
        let mut surface = page.surface();

        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let gradient = RadialGradient {
            cx: 100.0,
            cy: 100.0,
            cr: 30.0,
            fx: 120.0,
            fy: 120.0,
            fr: 60.0,
            transform: Default::default(),
            spread_method: SpreadMethod::Pad,
            stops: stops_with_3_luma(),
            anti_alias: false,
        };

        surface.set_fill(Some(Fill {
            paint: gradient.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&path);
    }
}

mod tiling {
    use krilla::num::NormalizedF32;
    use krilla::paint::{Fill, Pattern};
    use krilla::surface::Surface;
    use krilla_macros::visreg;

    use crate::{basic_pattern_stream, rect_to_path, red_fill};

    #[visreg(all)]
    fn pattern_tiling_basic(surface: &mut Surface) {
        let path = rect_to_path(20.0, 20.0, 180.0, 180.0);
        let stream_builder = surface.stream_builder();
        let pattern_stream = basic_pattern_stream(stream_builder);

        let pattern = Pattern {
            stream: pattern_stream,
            transform: Default::default(),
            width: 20.0,
            height: 20.0,
        };

        surface.set_fill(Some(Fill {
            paint: pattern.into(),
            opacity: NormalizedF32::new(0.5).unwrap(),
            rule: Default::default(),
        }));
        surface.draw_path(&path)
    }
}

mod given {
    use krilla::geom::Transform;
    use krilla::num::NormalizedF32;
    use krilla::page::Page;
    use krilla::paint::{
        AxialShading, Fill, FunctionShading, Paint, PlacedPattern, RadialShading, ShadingStop,
    };
    use krilla_macros::snapshot;

    use crate::{basic_pattern_stream, rect_to_path, red_fill};

    fn stop(offset: f32, color: [f32; 3]) -> ShadingStop {
        ShadingStop { offset, color }
    }

    fn fill_with_shading(page: &mut Page, stops: Vec<ShadingStop>) {
        let mut surface = page.surface();
        let shading = AxialShading {
            coords: [86.724022, 135.291794, 113.275978, -15.2917938],
            matrix: Transform::from_row(0.75, 0.0, 0.0, -0.75, 15.0, 826.92),
            stops,
        };

        surface.set_fill(Some(Fill {
            paint: shading.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&rect_to_path(20.0, 20.0, 180.0, 180.0));
    }

    fn fill_with_paint(page: &mut Page, paint: Paint) {
        let mut surface = page.surface();
        surface.set_fill(Some(Fill {
            paint,
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&rect_to_path(20.0, 20.0, 180.0, 180.0));
    }

    #[snapshot]
    fn pattern_radial_shading_given(page: &mut Page) {
        let shading = RadialShading {
            coords: [100.0, 100.0, 0.0, 100.0, 100.0, 80.0],
            matrix: Transform::from_row(0.75, 0.0, 0.0, -0.375, 0.0, 200.0),
            stops: vec![
                stop(0.0, [0.9961, 0.9529, 0.7804]),
                stop(1.0, [0.851, 0.4667, 0.0235]),
            ],
        };
        fill_with_paint(page, shading.into());
    }

    #[snapshot]
    fn pattern_function_shading_given(page: &mut Page) {
        let shading = FunctionShading {
            domain: [0.0, 10.0, 0.0, 10.0],
            matrix: Transform::from_row(20.0, 0.0, 0.0, 20.0, 0.0, 0.0),
            code: b"{pop dup truncate sub .5 le {1 0 0} {0 0 1} ifelse}".to_vec(),
        };
        fill_with_paint(page, shading.into());
    }

    // The colors keep the four decimals they are given with.
    #[snapshot]
    fn pattern_axial_shading_two_stops(page: &mut Page) {
        fill_with_shading(
            page,
            vec![
                stop(0.0, [0.8196, 0.1412, 0.1843]),
                stop(1.0, [0.1216, 0.4353, 0.9216]),
            ],
        );
    }

    // The matrix is not combined with the transform of the surface.
    #[snapshot]
    fn pattern_axial_shading_under_transform(page: &mut Page) {
        let mut surface = page.surface();
        surface.push_transform(&Transform::from_scale(2.0, 2.0));
        let shading = AxialShading {
            coords: [0.0, 0.0, 200.0, 0.0],
            matrix: Transform::from_row(0.75, 0.0, 0.0, -0.75, 15.0, 826.92),
            stops: vec![
                stop(0.0, [0.8196, 0.1412, 0.1843]),
                stop(1.0, [0.1216, 0.4353, 0.9216]),
            ],
        };
        surface.set_fill(Some(Fill {
            paint: shading.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&rect_to_path(10.0, 10.0, 90.0, 90.0));
        surface.pop();
    }

    // A stop that repeats an offset is kept: the bounds are the caller's.
    #[snapshot]
    fn pattern_axial_shading_stitched(page: &mut Page) {
        fill_with_shading(
            page,
            vec![
                stop(0.0, [0.8196, 0.1412, 0.1843]),
                stop(0.3, [0.8196, 0.1412, 0.1843]),
                stop(0.30001003, [0.1216, 0.4353, 0.9216]),
                stop(1.0, [0.1216, 0.4353, 0.9216]),
            ],
        );
    }

    #[snapshot]
    fn pattern_axial_shading_single_stop(page: &mut Page) {
        fill_with_shading(page, vec![stop(0.5, [0.25, 0.5, 0.75])]);
    }

    #[snapshot]
    fn pattern_axial_shading_no_stop(page: &mut Page) {
        fill_with_shading(page, vec![]);
    }

    // No device color space: the shading is in the sRGB profile.
    #[snapshot(settings_7)]
    fn pattern_axial_shading_pdf_a2b(page: &mut Page) {
        fill_with_shading(
            page,
            vec![
                stop(0.0, [0.8196, 0.1412, 0.1843]),
                stop(1.0, [0.1216, 0.4353, 0.9216]),
            ],
        );
    }

    fn fill_with_placed_pattern(page: &mut Page, opacity: f32) {
        let mut surface = page.surface();
        // The transform of the surface applies to the path, not to the
        // pattern.
        surface.push_transform(&Transform::from_scale(2.0, 2.0));
        let stream_builder = surface.stream_builder();
        let pattern_stream = basic_pattern_stream(stream_builder);

        let pattern = PlacedPattern {
            stream: pattern_stream,
            matrix: Transform::from_row(1.25, 0.0, 0.0, -1.40625, -0.00000095367432, 842.0),
            bbox: [8.4000006, 2.1902466, 32.400002, 18.190247],
            x_step: 24.0,
            y_step: 16.0,
        };

        surface.set_fill(Some(Fill {
            paint: pattern.into(),
            opacity: NormalizedF32::new(opacity).unwrap(),
            rule: Default::default(),
        }));
        surface.draw_path(&rect_to_path(10.0, 10.0, 90.0, 90.0));
        surface.pop();
    }

    #[snapshot]
    fn pattern_placed_basic(page: &mut Page) {
        fill_with_placed_pattern(page, 1.0);
    }

    #[snapshot]
    fn pattern_placed_with_opacity(page: &mut Page) {
        fill_with_placed_pattern(page, 0.5);
    }

    // The cell writes its own opacity, over that of the path.
    #[snapshot]
    fn pattern_placed_with_opacity_written(page: &mut Page) {
        let mut surface = page.surface();
        let pattern_stream = {
            let mut stream_builder = surface.stream_builder();
            let mut cell = stream_builder.surface();
            cell.write_opacity();
            cell.set_fill(Some(red_fill(1.0)));
            cell.draw_path(&rect_to_path(0.0, 0.0, 10.0, 10.0));
            cell.finish();
            stream_builder.finish()
        };

        let pattern = PlacedPattern {
            stream: pattern_stream,
            matrix: Transform::from_row(1.0, 0.0, 0.0, -1.0, 0.0, 200.0),
            bbox: [0.0, 0.0, 20.0, 20.0],
            x_step: 20.0,
            y_step: 20.0,
        };

        surface.set_fill(Some(Fill {
            paint: pattern.into(),
            opacity: NormalizedF32::new(0.5).unwrap(),
            rule: Default::default(),
        }));
        surface.draw_path(&rect_to_path(20.0, 20.0, 180.0, 180.0));
    }

    // The steps are not the size of the bounding box.
    #[snapshot]
    fn pattern_placed_steps_larger_than_cell(page: &mut Page) {
        let mut surface = page.surface();
        let stream_builder = surface.stream_builder();
        let pattern_stream = basic_pattern_stream(stream_builder);

        let pattern = PlacedPattern {
            stream: pattern_stream,
            matrix: Transform::from_row(1.0, 0.0, 0.0, -1.0, 0.0, 200.0),
            bbox: [0.0, 0.0, 20.0, 20.0],
            x_step: 30.0,
            y_step: 250.0,
        };

        surface.set_fill(Some(Fill {
            paint: pattern.into(),
            opacity: NormalizedF32::ONE,
            rule: Default::default(),
        }));
        surface.draw_path(&rect_to_path(20.0, 20.0, 180.0, 180.0));
    }
}
