mod bitmap {
    use krilla::Document;
    use krilla_macros::visreg;

    use crate::{all_glyphs_to_pdf, NOTO_COLOR_EMOJI_CBDT};

    #[visreg(document, all)]
    fn font_noto_color_emoji_cbdt(document: &mut Document) {
        let font_data = NOTO_COLOR_EMOJI_CBDT.clone();
        all_glyphs_to_pdf(font_data, None, false, document);
    }

    #[cfg(target_os = "macos")]
    #[visreg(document, all)]
    fn font_apple_color_emoji(document: &mut Document) {
        let font_data: crate::Data = std::fs::read("/System/Library/Fonts/Apple Color Emoji.ttc")
            .unwrap()
            .into();
        all_glyphs_to_pdf(font_data, None, false, document);
    }
}

mod colr {
    use krilla::geom::Point;
    use krilla::page::PageSettings;
    use krilla::paint::Stroke;
    use krilla::surface::Surface;
    use krilla::text::TextDirection;
    use krilla::text::{Font, GlyphId};
    use krilla::Document;
    use krilla_macros::visreg;

    use crate::{
        all_glyphs_to_pdf, blue_stroke, purple_fill, COLR_TEST_GLYPHS, NOTO_COLOR_EMOJI_COLR,
    };

    #[visreg(document)]
    fn font_colr_test_glyphs(document: &mut Document) {
        let font_data = COLR_TEST_GLYPHS.clone();

        let glyphs = (0..=220)
            .map(|n| (GlyphId::new(n), "".to_string()))
            .collect::<Vec<_>>();

        all_glyphs_to_pdf(font_data, Some(glyphs), false, document);
    }

    #[visreg]
    fn font_colr_context_color(surface: &mut Surface) {
        let font_data = COLR_TEST_GLYPHS.clone();
        let font = Font::new(font_data, 0).unwrap();

        let text = [
            0xf0b00, 0xf0b01, 0xf0b02, 0xf0b03, 0xf0b04, 0xf0b05, 0xf0b06, 0xf0b07,
        ]
        .into_iter()
        .map(|n| char::from_u32(n).unwrap().to_string())
        .collect::<Vec<_>>()
        .join(" ");

        surface.draw_text(
            Point::from_xy(0., 30.0),
            font.clone(),
            15.0,
            &text,
            false,
            TextDirection::Auto,
        );

        surface.set_fill(Some(purple_fill(1.0)));
        surface.draw_text(
            Point::from_xy(0., 50.0),
            font.clone(),
            15.0,
            &text,
            false,
            TextDirection::Auto,
        );

        surface.draw_text(
            Point::from_xy(0., 70.0),
            font.clone(),
            15.0,
            &text,
            true,
            TextDirection::Auto,
        );

        surface.set_fill(None);
        surface.set_stroke(Some(Stroke::default()));
        surface.draw_text(
            Point::from_xy(0., 130.0),
            font.clone(),
            15.0,
            &text,
            false,
            TextDirection::Auto,
        );

        // Since it a COLR glyph, it will still be filled, but the color should be taken from
        // the stroke.
        surface.set_stroke(Some(blue_stroke(1.0)));
        surface.draw_text(
            Point::from_xy(0., 150.0),
            font.clone(),
            15.0,
            &text,
            false,
            TextDirection::Auto,
        );

        surface.draw_text(
            Point::from_xy(0., 170.0),
            font.clone(),
            15.0,
            &text,
            true,
            TextDirection::Auto,
        );
    }

    // We don't run on pdf.js because it leads to a high pixel difference in CI
    // for some reason.
    #[visreg(document, pdfium, mupdf, pdfbox, ghostscript, poppler, quartz)]
    fn font_noto_color_emoji_colr(document: &mut Document) {
        let font_data = NOTO_COLOR_EMOJI_COLR.clone();
        all_glyphs_to_pdf(font_data, None, false, document);
    }

    #[visreg(document)]
    fn font_noto_color_emoji_composite_modes(document: &mut Document) {
        let font = Font::new(NOTO_COLOR_EMOJI_COLR.clone(), 0).unwrap();
        let emojis = include_str!("../../assets/emojis_colr_composite.txt");
        let emojis = emojis.split_whitespace().collect::<Vec<_>>();

        let cell_size = 40.0;
        let num_cols = 10;
        let height = (emojis.len() as f32 / num_cols as f32).ceil() * cell_size;

        let mut page = document.start_page_with(PageSettings::from_wh(400.0, height).unwrap());
        let mut surface = page.surface();

        for (i, emoji) in emojis.iter().enumerate() {
            let col = i % num_cols;
            let row = i / num_cols;

            surface.draw_text(
                Point::from_xy(col as f32 * cell_size, row as f32 * cell_size + 34.0),
                font.clone(),
                32.0,
                emoji,
                false,
                TextDirection::Auto,
            );
        }
    }
}

mod svg {
    use krilla::geom::Point;
    use krilla::surface::Surface;
    use krilla::text::{Font, TextDirection};
    use krilla::Document;
    use krilla_macros::visreg;

    use crate::{
        all_glyphs_to_pdf, purple_fill, red_fill, EMOJI_ONE, NOTO_COLOR_EMOJI_SVG, SVG_EXTRA,
        TWITTER_COLOR_EMOJI,
    };

    #[visreg(document, all)]
    fn font_twitter_color_emoji(document: &mut Document) {
        let font_data = TWITTER_COLOR_EMOJI.clone();
        all_glyphs_to_pdf(font_data, None, false, document);
    }

    #[visreg(document)]
    fn font_emoji_one(document: &mut Document) {
        let font_data = EMOJI_ONE.clone();
        all_glyphs_to_pdf(font_data, None, false, document);
    }

    #[visreg(document, all)]
    fn font_noto_color_emoji_svg(document: &mut Document) {
        let font_data = NOTO_COLOR_EMOJI_SVG.clone();
        all_glyphs_to_pdf(font_data, None, false, document);
    }

    #[visreg]
    fn font_svg_extra(surface: &mut Surface) {
        let font_data = SVG_EXTRA.clone();
        let font = Font::new(font_data, 0).unwrap();

        surface.set_fill(Some(purple_fill(1.0)));
        surface.draw_text(
            Point::from_xy(0., 30.0),
            font.clone(),
            30.0,
            "😀",
            false,
            TextDirection::Auto,
        );

        surface.set_fill(Some(red_fill(1.0)));
        surface.draw_text(
            Point::from_xy(30., 30.0),
            font.clone(),
            30.0,
            "😀",
            false,
            TextDirection::Auto,
        );
    }
}

mod cid {
    use krilla::geom::Point;
    use krilla::page::Page;
    use krilla::surface::Surface;
    use krilla::text::{Font, TextDirection};
    use krilla_macros::{snapshot, visreg};

    use crate::{
        ASSETS_PATH, DEJAVU_SANS_MONO, FONT_PATH, LATIN_MODERN_ROMAN, NEW_CM_MATH, NOTO_SANS,
        NOTO_SANS_ARABIC,
    };

    #[visreg(all)]
    fn font_ttf_simple_text(surface: &mut Surface) {
        let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
        surface.draw_text(
            Point::from_xy(0.0, 100.0),
            font,
            32.0,
            "hello world",
            false,
            TextDirection::Auto,
        );
    }

    #[visreg(all)]
    fn font_cff_simple_text(surface: &mut Surface) {
        let font = Font::new(LATIN_MODERN_ROMAN.clone(), 0).unwrap();
        surface.draw_text(
            Point::from_xy(0.0, 100.0),
            font,
            32.0,
            "hello world",
            false,
            TextDirection::Auto,
        );
    }

    #[visreg(all)]
    fn font_arabic_simple_text(surface: &mut Surface) {
        let font = Font::new(NOTO_SANS_ARABIC.clone(), 0).unwrap();
        surface.draw_text(
            Point::from_xy(0.0, 100.0),
            font,
            32.0,
            "مرحبا بالعالم",
            false,
            TextDirection::Auto,
        );
    }

    #[cfg(target_os = "macos")]
    #[visreg]
    fn font_ttc(surface: &mut Surface) {
        let font_data: crate::Data = std::fs::read("/System/Library/Fonts/Supplemental/Songti.ttc")
            .unwrap()
            .into();
        let font_1 = Font::new(font_data.clone(), 0).unwrap();
        let font_2 = Font::new(font_data.clone(), 3).unwrap();
        let font_3 = Font::new(font_data, 6).unwrap();

        surface.draw_text(
            Point::from_xy(0.0, 75.0),
            font_1.clone(),
            20.0,
            "这是一段测试文字。",
            false,
            TextDirection::Auto,
        );
        surface.draw_text(
            Point::from_xy(0.0, 100.0),
            font_2.clone(),
            20.0,
            "这是一段测试文字。",
            false,
            TextDirection::Auto,
        );
        surface.draw_text(
            Point::from_xy(0.0, 125.0),
            font_3.clone(),
            20.0,
            "这是一段测试文字。",
            false,
            TextDirection::Auto,
        );
    }

    // See https://github.com/typst/typst/issues/6185. On the one hand, we were not using
    // the typographic ascender/descender if available, and on the other hand we were
    // calculating the font bbox wrongly.
    #[snapshot]
    fn font_wrong_metrics(page: &mut Page) {
        let mut surface = page.surface();

        let font_data: crate::Data = std::fs::read(FONT_PATH.join("NotoSerifSC_subset1.ttf"))
            .unwrap()
            .into();
        let font = Font::new(font_data.clone(), 0).unwrap();

        surface.draw_text(
            Point::from_xy(0.0, 25.0),
            font.clone(),
            25.0,
            "智",
            false,
            TextDirection::Auto,
        );
    }

    // Follow-up to https://github.com/typst/typst/issues/6185, we also forgot to convert the
    // font bbox to font units.
    #[snapshot]
    fn font_wrong_metrics_2(page: &mut Page) {
        let mut surface = page.surface();

        let font_data = DEJAVU_SANS_MONO.clone();
        let font = Font::new(font_data.clone(), 0).unwrap();

        surface.draw_text(
            Point::from_xy(0.0, 25.0),
            font.clone(),
            25.0,
            "H",
            false,
            TextDirection::Auto,
        );
    }

    // See https://github.com/typst/typst/issues/6671.
    #[snapshot]
    fn font_wrong_metrics_3(page: &mut Page) {
        let mut surface = page.surface();

        let font_data = NEW_CM_MATH.clone();
        let font = Font::new(font_data.clone(), 0).unwrap();

        surface.draw_text(
            Point::from_xy(0.0, 50.0),
            font.clone(),
            25.0,
            "a + b = c",
            false,
            TextDirection::Auto,
        );
    }
}

mod type3 {
    use krilla::geom::Point;
    use krilla::page::Page;
    use krilla::text::{Font, TextDirection};
    use krilla_macros::snapshot;

    use crate::TWITTER_COLOR_EMOJI;

    #[snapshot(settings_1)]
    fn font_type3_color_glyphs(page: &mut Page) {
        let font = Font::new(TWITTER_COLOR_EMOJI.clone(), 0).unwrap();
        let mut surface = page.surface();

        surface.draw_text(
            Point::from_xy(0.0, 25.0),
            font.clone(),
            25.0,
            "😀😃",
            false,
            TextDirection::Auto,
        );
    }

    #[snapshot(settings_17)]
    fn font_type3_pdf_14(page: &mut Page) {
        let font = Font::new(TWITTER_COLOR_EMOJI.clone(), 0).unwrap();
        let mut surface = page.surface();

        surface.draw_text(
            Point::from_xy(0.0, 25.0),
            font.clone(),
            25.0,
            "😀",
            false,
            TextDirection::Auto,
        );
    }

    #[snapshot]
    fn font_type3_with_not_def(page: &mut Page) {
        let mut surface = page.surface();

        surface.draw_text(
            Point::from_xy(0.0, 100.0),
            Font::new(TWITTER_COLOR_EMOJI.clone(), 0).unwrap(),
            32.0,
            "H😄",
            false,
            TextDirection::Auto,
        );
    }
}

mod type3_shape {
    use std::sync::Arc;

    use krilla::geom::{PathBuilder, Point, Rect};
    use krilla::page::Page;
    use krilla::paint::{LinearGradient, SpreadMethod};
    use krilla::surface::{Location, TextOrigin};
    use krilla::text::{Font, Glyph, GlyphId, KrillaGlyph, Tag, TextDirection};
    use krilla::Document;
    use krilla_macros::snapshot;

    use crate::{
        blue_fill, blue_stroke, red_fill, settings_1, stops_with_2_solid_1, LATIN_MODERN_ROMAN,
        NOTO_SANS, NOTO_SANS_VAR, TWITTER_COLOR_EMOJI,
    };

    fn shape_font(data: &crate::Data) -> Font {
        Font::new(data.clone(), 0)
            .unwrap()
            .with_type3_shape_glyphs(true)
    }

    fn draw(page: &mut Page, font: Font, text: &str) {
        let mut surface = page.surface();
        surface.draw_text(
            Point::from_xy(0.0, 50.0),
            font,
            16.0,
            text,
            false,
            TextDirection::Auto,
        );
    }

    #[snapshot(settings_1)]
    fn font_type3_shape_glyphs_ttf(page: &mut Page) {
        draw(page, shape_font(&NOTO_SANS), "A line of text.");
    }

    #[snapshot(settings_1)]
    fn font_type3_shape_glyphs_cff(page: &mut Page) {
        draw(page, shape_font(&LATIN_MODERN_ROMAN), "A line of text.");
    }

    // The same font data can be used as a CID font and as a Type 3 font
    // in the same document.
    #[snapshot(settings_1)]
    fn font_type3_shape_glyphs_on_and_off(page: &mut Page) {
        let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
        assert!(!font.type3_shape_glyphs());
        let shape_font = font.with_type3_shape_glyphs(true);
        assert!(shape_font.type3_shape_glyphs());
        assert_ne!(font, shape_font);
        assert_eq!(font, shape_font.with_type3_shape_glyphs(false));

        let mut surface = page.surface();
        for (y, font) in [(30.0, font), (60.0, shape_font)] {
            surface.draw_text(
                Point::from_xy(0.0, y),
                font,
                16.0,
                "Hi!",
                false,
                TextDirection::Auto,
            );
        }
    }

    // Shape glyphs are painted with the active fill, so the same glyph is only
    // written once, regardless of the paint. The stroke is drawn as paths, since
    // the text rendering mode has no effect on Type 3 fonts.
    #[snapshot(settings_1)]
    fn font_type3_shape_glyphs_fill_and_stroke(page: &mut Page) {
        let font = shape_font(&NOTO_SANS);
        let mut surface = page.surface();
        let draw = |surface: &mut krilla::surface::Surface, y: f32| {
            surface.draw_text(
                Point::from_xy(0.0, y),
                font.clone(),
                16.0,
                "Hi",
                false,
                TextDirection::Auto,
            );
        };

        // Fill only, default paint.
        draw(&mut surface, 20.0);

        // Fill only, solid color.
        surface.set_fill(Some(red_fill(1.0)));
        draw(&mut surface, 40.0);

        // Fill only, gradient.
        surface.set_fill(Some(krilla::paint::Fill {
            paint: LinearGradient {
                x1: 0.0,
                y1: 0.0,
                x2: 20.0,
                y2: 0.0,
                transform: Default::default(),
                spread_method: SpreadMethod::Pad,
                stops: stops_with_2_solid_1(),
                anti_alias: false,
            }
            .into(),
            ..Default::default()
        }));
        draw(&mut surface, 60.0);

        // Fill and stroke.
        surface.set_fill(Some(blue_fill(1.0)));
        surface.set_stroke(Some(blue_stroke(1.0)));
        draw(&mut surface, 80.0);

        // Stroke only.
        surface.set_fill(None);
        draw(&mut surface, 100.0);
    }

    #[snapshot(settings_1)]
    fn font_type3_shape_glyphs_variable(page: &mut Page) {
        let font = Font::new_variable(NOTO_SANS_VAR.clone(), 0, &[(Tag::new(b"wght"), 900.0)])
            .unwrap()
            .with_type3_shape_glyphs(true);
        draw(page, font, "Hi");
    }

    // Color glyphs are not affected and share the Type 3 font with the shape glyphs.
    // A glyph without an outline (here `.notdef`) gets an empty glyph procedure.
    #[snapshot(settings_1)]
    fn font_type3_shape_glyphs_with_color_glyphs(page: &mut Page) {
        draw(page, shape_font(&TWITTER_COLOR_EMOJI), "H😄");
    }

    // The outlines are given by the user: a box for `H`, nothing for the other glyphs.
    #[snapshot(settings_1)]
    fn font_type3_given_outlines(page: &mut Page) {
        let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
        let outlines = |size: f32| {
            Arc::new(move |glyph: GlyphId| {
                (glyph.to_u32() == 43).then(|| {
                    let mut builder = PathBuilder::new();
                    builder.push_rect(Rect::from_xywh(50.0, 0.0, size, size).unwrap());
                    builder.finish().unwrap()
                })
            })
        };
        let boxed = font.with_type3_glyph_outlines(1, outlines(500.0));
        assert!(boxed.type3_shape_glyphs());
        assert_ne!(font, boxed);
        assert_ne!(font.with_type3_shape_glyphs(true), boxed);
        assert_ne!(boxed, font.with_type3_glyph_outlines(2, outlines(600.0)));
        assert_eq!(boxed, font.with_type3_glyph_outlines(1, outlines(500.0)));
        draw(page, boxed, "Hi");
    }

    // The start is relative to the origin.
    #[snapshot(settings_1)]
    fn font_text_origin(page: &mut Page) {
        let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
        let glyph = [KrillaGlyph::new(
            GlyphId::new(43),
            0.741,
            0.0,
            0.0,
            0.0,
            0..1,
            None,
        )];
        let mut surface = page.surface();
        surface.set_text_origin(Some(TextOrigin {
            point: Point::from_xy(10.0, 50.0),
            slant: 0.0,
        }));
        surface.draw_glyphs(
            Point::from_xy(5.5, -2.0),
            &glyph,
            font.clone(),
            "H",
            16.0,
            false,
        );
        surface.set_text_origin(None);
        surface.draw_glyphs(Point::from_xy(5.5, 20.0), &glyph, font, "H", 16.0, false);
    }

    // The subset of one glyph has a spare one, with its width.
    #[snapshot(settings_1)]
    fn font_subset_of_one_glyph(page: &mut Page) {
        let mut surface = page.surface();
        surface.draw_glyphs(
            Point::from_xy(5.5, 20.0),
            &[KrillaGlyph::new(
                GlyphId::new(43),
                0.741,
                0.0,
                0.0,
                0.0,
                0..1,
                None,
            )],
            Font::new(NOTO_SANS.clone(), 0).unwrap(),
            "H",
            16.0,
            false,
        );
    }

    // The text leans in its matrix, and as paths in the same way.
    #[snapshot(settings_1)]
    fn font_text_origin_slanted(page: &mut Page) {
        let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
        let glyph = [KrillaGlyph::new(
            GlyphId::new(43),
            0.741,
            0.0,
            0.0,
            0.0,
            0..1,
            None,
        )];
        let mut surface = page.surface();
        surface.set_text_origin(Some(TextOrigin {
            point: Point::from_xy(10.0, 50.0),
            slant: 0.25,
        }));
        for outlined in [false, true] {
            surface.draw_glyphs(
                Point::from_xy(5.5, -2.0),
                &glyph,
                font.clone(),
                "H",
                16.0,
                outlined,
            );
        }
        surface.set_text_origin(None);
    }

    // A space that is written with the embedded font program: the glyph after it has no
    // position of its own.
    #[snapshot(settings_1)]
    fn font_type3_shape_glyphs_font_program(page: &mut Page) {
        struct Mixed(KrillaGlyph, bool);

        impl Glyph for Mixed {
            fn glyph_id(&self) -> GlyphId {
                self.0.glyph_id()
            }

            fn text_range(&self) -> std::ops::Range<usize> {
                self.0.text_range()
            }

            fn x_advance(&self, size: f32) -> f32 {
                self.0.x_advance(size)
            }

            fn x_offset(&self, size: f32) -> f32 {
                self.0.x_offset(size)
            }

            fn y_offset(&self, size: f32) -> f32 {
                self.0.y_offset(size)
            }

            fn y_advance(&self, size: f32) -> f32 {
                self.0.y_advance(size)
            }

            fn location(&self) -> Option<Location> {
                None
            }

            fn uses_font_program(&self) -> bool {
                self.1
            }
        }

        let glyph = |id, advance: f32, at, font_program| {
            let advance = advance / 1000.0;
            let glyph =
                KrillaGlyph::new(GlyphId::new(id), advance, 0.0, 0.0, 0.0, at..at + 1, None);
            Mixed(glyph, font_program)
        };
        // The second space is a Type 3 glyph, the third one is wider than the font says.
        let glyphs = [
            glyph(43, 741.0, 0, false),
            glyph(3, 260.0, 1, true),
            glyph(43, 741.0, 2, false),
            glyph(3, 260.0, 3, false),
            glyph(43, 741.0, 4, false),
            glyph(3, 300.0, 5, true),
            glyph(43, 741.0, 6, false),
        ];
        page.surface().draw_glyphs(
            Point::from_xy(0.0, 50.0),
            &glyphs,
            shape_font(&NOTO_SANS),
            "H H H H",
            16.0,
            false,
        );
    }

    #[test]
    fn font_type3_shape_glyphs_more_than_256_glyphs() {
        let count_fonts = |font: Font| {
            let mut document = Document::new_with(settings_1());
            let mut page = document.start_page();
            let mut surface = page.surface();

            let glyphs = (1..=300)
                .map(|n| KrillaGlyph::new(GlyphId::new(n), 0.5, 0.0, 0.0, 0.0, 0..1, None))
                .collect::<Vec<_>>();
            for row in glyphs.chunks(30) {
                surface.draw_glyphs(
                    Point::from_xy(0.0, 50.0),
                    row,
                    font.clone(),
                    "A",
                    10.0,
                    false,
                );
            }

            surface.finish();
            page.finish();
            let pdf = document.finish().unwrap();
            let pdf = String::from_utf8_lossy(&pdf);

            (
                pdf.matches("/Subtype /Type3").count(),
                pdf.matches("/Subtype /Type0").count(),
                pdf.matches(" d1\n").count(),
            )
        };

        let font = Font::new(NOTO_SANS.clone(), 0).unwrap();
        assert_eq!(count_fonts(font.clone()), (0, 1, 0));
        // 256 glyphs in the first font, 44 in the second one.
        assert_eq!(count_fonts(font.with_type3_shape_glyphs(true)), (2, 0, 300));
    }
}
