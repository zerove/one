// 内层模块名与外层 `#[cfg(test)] mod tests` 不同名，避免 clippy
// `module_inception`（模块名与包含模块同名）。
mod primitive_tests {
    use super::super::data::{
        heatmap_level, markdown_blocks, metric_ring_percent, sparkline_points, unified_diff_lines,
        MarkdownBlock,
    };
    use super::super::feedback::countdown_parts;
    use super::super::form::{
        apply_bounds, button_variant_class, credit_card_brand, days_in_month,
        has_uppercase_and_lowercase, is_leap_year, parse_month, password_strength_score,
        replace_otp_character, shift_month, weekday,
    };
    use super::super::icon::{icon_path, SUPPORTED_ICONS};
    use super::super::nav::{pagination_items, wrapping_index};

    #[test]
    fn button_variants_map_to_cross_platform_btn_classes() {
        // 跨端契约：共享 Button 输出 app-shell BASE_CSS 定义的 btn-* 类（三端同效），
        // 不再输出 web-only 的 Tailwind 生成类。BASE_CSS 中必须存在对应选择器：
        // .btn-primary / .btn-outline（app-shell lib.rs）与 .btn-icon（同文件新增）。
        assert_eq!(button_variant_class("primary", false), "btn-primary");
        assert_eq!(button_variant_class("secondary", false), "btn-outline");
        assert_eq!(button_variant_class("icon", false), "btn-outline btn-icon");
        assert_eq!(button_variant_class("with-icon", false), "btn-primary");
        // disabled 保留对应 variant 类（弱化由 BASE_CSS :disabled 规则承担），不产出灰底组合类。
        assert_eq!(button_variant_class("primary", true), "btn-primary");
        assert_eq!(button_variant_class("secondary", true), "btn-outline");
        assert_eq!(button_variant_class("icon", true), "btn-outline btn-icon");
        assert_eq!(button_variant_class("with-icon", true), "btn-primary");
        // 契约名锁定：输出类只能是 BASE_CSS 已定义的 btn-* 集合，不得出现 Tailwind 类或未定义占位类。
        for variant in ["primary", "secondary", "icon", "with-icon"] {
            for class in button_variant_class(variant, false).split_whitespace() {
                assert!(
                    matches!(class, "btn-primary" | "btn-outline" | "btn-icon"),
                    "variant {variant} 输出未在 BASE_CSS 定义的类 {class}"
                );
            }
        }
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
        // 单点：水平居中线贯穿全宽。
        assert_eq!(sparkline_points(&[2.0], 100.0, 20.0), "0,10 100,10");
        let points = sparkline_points(&[1.0, 2.0, 3.0], 100.0, 20.0);
        assert!(points.starts_with("0.00,20.00"), "{points}");
        assert!(points.ends_with("100.00,0.00"), "{points}");
        assert!(points.contains("50.00,10.00"), "{points}");
        // 负值参与 min/max 缩放；降序序列首尾 y 对调。
        assert_eq!(
            sparkline_points(&[-5.0, 5.0], 100.0, 20.0),
            "0.00,20.00 100.00,0.00"
        );
        assert_eq!(
            sparkline_points(&[3.0, 1.0], 100.0, 20.0),
            "0.00,0.00 100.00,20.00"
        );
        let flat = sparkline_points(&[5.0, 5.0], 10.0, 10.0);
        assert!(flat.contains("0.00,5.00"), "{flat}");
        // 三点 flat：x 按索引均匀分布，y 恒为中线。
        assert_eq!(
            sparkline_points(&[5.0, 5.0, 5.0], 10.0, 10.0),
            "0.00,5.00 5.00,5.00 10.00,5.00"
        );
    }

    #[test]
    fn heatmap_level_boundary_and_overflow() {
        // max=0 提升为 1，避免除零；value 同步 clamp 到 1。
        assert_eq!(heatmap_level(0, 0), 0);
        assert_eq!(heatmap_level(1, 0), 4);
        assert_eq!(heatmap_level(5, 0), 4);
        // 四分位阈值（max=100）：[0,25)->0 [25,50)->1 [50,75)->2 [75,100)->3 =100->4。
        assert_eq!(heatmap_level(24, 100), 0);
        assert_eq!(heatmap_level(25, 100), 1);
        assert_eq!(heatmap_level(49, 100), 1);
        assert_eq!(heatmap_level(74, 100), 2);
        assert_eq!(heatmap_level(75, 100), 3);
        assert_eq!(heatmap_level(99, 100), 3);
        assert_eq!(heatmap_level(0, 1), 0);
        assert_eq!(heatmap_level(1, 1), 4);
        // u32::MAX 不溢出（旧实现 value*4 在 debug 下 panic）。
        assert_eq!(heatmap_level(u32::MAX, u32::MAX), 4);
        assert_eq!(heatmap_level(u32::MAX / 2, u32::MAX), 1);
    }

    #[test]
    fn markdown_blocks_heading_levels_and_non_headings() {
        // 整串相等锁顺序；不支持 #### 与无空格标题，回退段落；有序列表亦当段落。
        assert_eq!(
            markdown_blocks("## H2\n### H3\n#### H4\n#nospace\n1. numbered"),
            vec![
                MarkdownBlock::Heading(2, "H2".to_string()),
                MarkdownBlock::Heading(3, "H3".to_string()),
                MarkdownBlock::Paragraph("#### H4".to_string()),
                MarkdownBlock::Paragraph("#nospace".to_string()),
                MarkdownBlock::Paragraph("1. numbered".to_string()),
            ]
        );
        // 前导空白先 trim 再识别；`* ` 与 `- ` 均为 bullet，`-item` 无空格回退段落。
        assert_eq!(
            markdown_blocks("  - a\n* b\n-item"),
            vec![
                MarkdownBlock::Bullet("a".to_string()),
                MarkdownBlock::Bullet("b".to_string()),
                MarkdownBlock::Paragraph("-item".to_string()),
            ]
        );
        assert!(markdown_blocks("").is_empty());
        assert!(markdown_blocks("  \n\n\t\n").is_empty());
    }

    #[test]
    fn markdown_blocks_code_fence_edges() {
        // 未闭合围栏：收尾仍输出已收集代码（非空）。
        assert_eq!(
            markdown_blocks("```\ncode1\ncode2"),
            vec![MarkdownBlock::Code("code1\ncode2".to_string())]
        );
        // 带语言标记的围栏同样开关；围栏内不解析标题且保留缩进/空行。
        assert_eq!(
            markdown_blocks("```rust\n# not heading\n  indented\n\nx\n```"),
            vec![MarkdownBlock::Code(
                "# not heading\n  indented\n\nx".to_string()
            )]
        );
        // 空代码块：闭合时输出空 Code；仅未闭合空围栏不输出。
        assert_eq!(
            markdown_blocks("```\n```"),
            vec![MarkdownBlock::Code(String::new())]
        );
        assert!(markdown_blocks("```").is_empty());
    }

    #[test]
    fn unified_diff_lines_empty_and_one_sided() {
        assert!(unified_diff_lines("", "").is_empty());
        assert_eq!(
            unified_diff_lines("", "a\nb"),
            vec![
                ("+".to_string(), "a".to_string()),
                ("+".to_string(), "b".to_string())
            ]
        );
        assert_eq!(
            unified_diff_lines("a\nb", ""),
            vec![
                ("-".to_string(), "a".to_string()),
                ("-".to_string(), "b".to_string())
            ]
        );
        // 尾随换行不产生空行（str::lines 语义一致）。
        assert_eq!(
            unified_diff_lines("a\n", "a"),
            vec![(" ".to_string(), "a".to_string())]
        );
    }

    #[test]
    fn metric_ring_percent_zero_and_fraction_edges() {
        assert_eq!(metric_ring_percent(0, 0), 0.0);
        assert_eq!(metric_ring_percent(25, 100), 25.0);
        assert_eq!(metric_ring_percent(u32::MAX, u32::MAX), 100.0);
        let third = metric_ring_percent(1, 3);
        assert!((third - 33.333_336).abs() < 0.001, "{third}");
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
            assert!(
                icon_path(name).is_some_and(|path| path.starts_with(['M', 'm'])),
                "图标 {name} 缺少 path 或 path 异常"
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

    #[test]
    fn parse_month_accepts_valid_and_rejects_malformed() {
        assert!(parse_month("2026-12").is_some_and(|v| v == (2026, 12)));
        assert!(parse_month("2026-1").is_some_and(|v| v == (2026, 1)));
        assert!(parse_month("2026-13").is_none());
        assert!(parse_month("2026-00").is_none());
        assert!(parse_month("2026-12-01").is_none());
        assert!(parse_month("2026/12").is_none());
        assert!(parse_month("2026-").is_none());
        assert!(parse_month("abc-12").is_none());
        assert!(parse_month("-2026-12").is_none());
    }

    #[test]
    fn uppercase_lowercase_detector_requires_both_ascii_cases() {
        assert!(has_uppercase_and_lowercase("aB"));
        assert!(!has_uppercase_and_lowercase("abc"));
        assert!(!has_uppercase_and_lowercase("ABC"));
        assert!(!has_uppercase_and_lowercase(""));
        assert!(!has_uppercase_and_lowercase("A1!"));
        assert!(!has_uppercase_and_lowercase("aÉ"));
    }

    #[test]
    fn credit_card_brand_edge_prefixes_fall_back_to_card() {
        assert_eq!(credit_card_brand(""), "Card");
        assert_eq!(credit_card_brand("3"), "Card");
        assert_eq!(credit_card_brand("37"), "Amex");
        assert_eq!(credit_card_brand("35"), "Card");
        assert_eq!(credit_card_brand("call 4242"), "Visa");
    }

    #[test]
    fn apply_bounds_reversed_bounds_upper_wins() {
        assert_eq!(apply_bounds(5, Some(10), Some(3)), 3);
    }

    #[test]
    fn shift_month_falls_back_on_invalid_input() {
        assert_eq!(shift_month("bad", 1), "2027-01");
        assert_eq!(shift_month("2026-13", -1), "2026-11");
    }

    #[test]
    fn countdown_parts_exact_day_boundary() {
        assert_eq!(countdown_parts(86_400), (1, 0, 0, 0));
    }

    #[test]
    fn button_variant_unknown_falls_back_to_primary() {
        assert_eq!(
            button_variant_class("unknown-variant", false),
            "btn-primary"
        );
    }

    #[test]
    fn replace_otp_character_out_of_bounds_cases() {
        assert_eq!(replace_otp_character("12", 5, ""), "12");
        assert_eq!(replace_otp_character("12", 5, "9"), "12   9");
    }

    #[test]
    fn password_strength_score_weakest_nonempty_is_one() {
        assert_eq!(password_strength_score("a", 8), 1);
    }
}
