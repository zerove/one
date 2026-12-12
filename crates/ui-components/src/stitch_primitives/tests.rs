// 内层模块名与外层 `#[cfg(test)] mod tests` 不同名，避免 clippy
// `module_inception`（模块名与包含模块同名）。
mod primitive_tests {
    use super::super::data::{
        heatmap_level, markdown_blocks, metric_ring_percent, sparkline_points, unified_diff_lines,
        MarkdownBlock,
    };
    use super::super::feedback::countdown_parts;
    use super::super::form::{
        apply_bounds, button_variant_class, credit_card_brand, days_in_month, is_leap_year,
        password_strength_score, replace_otp_character, shift_month, weekday,
    };
    use super::super::icon::{icon_path, SUPPORTED_ICONS};
    use super::super::nav::{pagination_items, wrapping_index};

    #[test]
    fn button_variants_map_to_stitch_classes_and_disabled() {
        assert!(button_variant_class("primary", false).contains("bg-light-primary"));
        assert!(
            button_variant_class("secondary", false).contains("bg-light-surface-container-lowest")
        );
        assert!(button_variant_class("icon", false).contains("w-9 h-9"));
        assert!(button_variant_class("with-icon", false).contains("bg-light-secondary"));
        assert!(button_variant_class("primary", true).contains("cursor-not-allowed"));
    }

    #[test]
    fn credit_card_brand_detects_common_networks() {
        assert_eq!(credit_card_brand("4242 4242 4242 4242"), "Visa");
        assert_eq!(credit_card_brand("3411"), "Amex");
        assert_eq!(credit_card_brand("5100"), "Mastercard");
        assert_eq!(credit_card_brand("6011"), "Discover");
        assert_eq!(credit_card_brand("9999"), "Card");
    }

    #[test]
    fn markdown_blocks_render_safe_block_subset() {
        let blocks = markdown_blocks("# Title\n\n- item\n\n```\ncode\n```\nparagraph");
        assert!(blocks.contains(&MarkdownBlock::Heading(1, "Title".to_string())));
        assert!(blocks.contains(&MarkdownBlock::Bullet("item".to_string())));
        assert!(blocks.contains(&MarkdownBlock::Code("code".to_string())));
        assert!(blocks.contains(&MarkdownBlock::Paragraph("paragraph".to_string())));
    }

    #[test]
    fn heatmap_level_scales_and_clamps() {
        assert_eq!(heatmap_level(0, 100), 0);
        assert_eq!(heatmap_level(50, 100), 2);
        assert_eq!(heatmap_level(100, 100), 4);
        assert_eq!(heatmap_level(120, 100), 4);
    }

    #[test]
    fn unified_diff_lines_marks_context_add_and_remove() {
        let diff = unified_diff_lines("a\nb\nc", "a\nx\nc");
        assert_eq!(diff[0], (" ".to_string(), "a".to_string()));
        assert!(diff.contains(&("-".to_string(), "b".to_string())));
        assert!(diff.contains(&("+".to_string(), "x".to_string())));
        assert_eq!(
            diff.last().cloned(),
            Some((" ".to_string(), "c".to_string()))
        );
    }

    #[test]
    fn countdown_parts_decomposes_seconds() {
        assert_eq!(countdown_parts(0), (0, 0, 0, 0));
        assert_eq!(countdown_parts(59), (0, 0, 0, 59));
        assert_eq!(countdown_parts(60), (0, 0, 1, 0));
        assert_eq!(countdown_parts(90_061), (1, 1, 1, 1));
    }

    #[test]
    fn metric_ring_percent_clamps_and_scales() {
        assert_eq!(metric_ring_percent(0, 100), 0.0);
        assert_eq!(metric_ring_percent(50, 100), 50.0);
        assert_eq!(metric_ring_percent(120, 100), 100.0);
        assert_eq!(metric_ring_percent(1, 0), 100.0);
    }

    #[test]
    fn carousel_wrapping_index_handles_both_directions() {
        assert_eq!(wrapping_index(0, 3, -1), 2);
        assert_eq!(wrapping_index(2, 3, 1), 0);
        assert_eq!(wrapping_index(1, 3, 1), 2);
        assert_eq!(wrapping_index(0, 0, 1), 0);
    }

    #[test]
    fn number_input_bounds_are_applied() {
        assert_eq!(apply_bounds(8, Some(1), Some(12)), 8);
        assert_eq!(apply_bounds(-4, Some(1), Some(12)), 1);
        assert_eq!(apply_bounds(99, Some(1), Some(12)), 12);
        assert_eq!(apply_bounds(99, None, None), 99);
    }

    #[test]
    fn otp_character_replacement_keeps_slots_stable() {
        assert_eq!(replace_otp_character("", 0, "1"), "1");
        assert_eq!(replace_otp_character("12", 1, "9"), "19");
        assert_eq!(replace_otp_character("1234", 1, ""), "1 34");
        assert_eq!(replace_otp_character("1234", 0, ""), " 234");
        assert_eq!(replace_otp_character("1234", 3, ""), "123");
    }

    #[test]
    fn password_strength_score_tracks_requirements() {
        assert_eq!(password_strength_score("", 8), 0);
        assert_eq!(password_strength_score("short", 8), 1);
        assert!(password_strength_score("password1", 8) > 1);
        assert_eq!(password_strength_score("Abcdefghijk1!", 8), 4);
    }

    #[test]
    fn sparkline_points_scale_min_max_and_flat_series() {
        assert_eq!(sparkline_points(&[], 100.0, 20.0), "");
        let points = sparkline_points(&[1.0, 2.0, 3.0], 100.0, 20.0);
        assert!(points.starts_with("0.00,20.00"), "{points}");
        assert!(points.ends_with("100.00,0.00"), "{points}");
        assert!(points.contains("50.00,10.00"), "{points}");
        let flat = sparkline_points(&[5.0, 5.0], 10.0, 10.0);
        assert!(flat.contains("0.00,5.00"), "{flat}");
    }

    #[test]
    fn pagination_items_preserves_edges_current_and_ellipsis() {
        assert_eq!(
            pagination_items(1, 5, 4),
            vec![Some(1), Some(2), Some(3), None, Some(5)]
        );
        assert_eq!(
            pagination_items(1, 5, 5),
            (1..=5).map(Some).collect::<Vec<_>>()
        );
        assert!(pagination_items(50, 100, 5).contains(&Some(50)));
        assert!(pagination_items(50, 100, 5).contains(&Some(1)));
        assert!(pagination_items(50, 100, 5).contains(&Some(100)));
        assert!(pagination_items(50, 100, 5).contains(&None));
    }

    #[test]
    fn icon_paths_cover_supported_names() {
        // 名单与路径表必须一一对应，未知名走空回退（不显示英文原文）。
        for name in SUPPORTED_ICONS {
            let path = icon_path(name);
            assert!(path.is_some(), "图标 {name} 缺少 path");
            assert!(
                path.unwrap().starts_with(['M', 'm']),
                "图标 {name} path 异常"
            );
        }
        assert_eq!(SUPPORTED_ICONS.len(), 26);
        assert!(icon_path("not_a_real_icon").is_none());
    }

    #[test]
    fn calendar_month_and_weekday_math() {
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(2100));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2026, 12), 31);
        assert_eq!(weekday(2026, 12, 8), 2); // Tuesday
        assert_eq!(shift_month("2026-01", -1), "2025-12");
        assert_eq!(shift_month("2026-12", 1), "2027-01");
    }
}
