// 内层模块名与外层 `#[cfg(test)] mod tests` 不同名，避免 clippy
// `module_inception`（模块名与包含模块同名）。
mod primitive_tests {
    use super::super::data::{
        heatmap_level, markdown_blocks, metric_ring_percent, sparkline_points, unified_diff_lines,
        MarkdownBlock,
    };
    use super::super::feedback::countdown_parts;
    use super::super::form::{
        action_blocked, apply_bounds, button_click_blocked, button_variant_class,
        credit_card_brand, days_in_month, has_uppercase_and_lowercase, input_event_blocked,
        is_leap_year, parse_month, password_strength_score, replace_otp_character,
        select_change_blocked, shift_month, toggle_event_blocked, weekday,
    };
    use super::super::icon::{icon_path, SUPPORTED_ICONS};
    use super::super::nav::{pagination_items, wrapping_index};

    #[test]
    fn button_variants_map_to_cross_platform_btn_classes() {
        // 跨端契约：共享 Button 输出 `btn-*` 语义类（BASE_CSS 过渡层 + 共享 Tailwind 产物共同定义），
        // 不输出 Tailwind 生成类。btn-danger 由共享 input @layer components 定义。
        assert_eq!(button_variant_class("primary", false), "btn-primary");
        assert_eq!(button_variant_class("secondary", false), "btn-outline");
        assert_eq!(button_variant_class("ghost", false), "btn-ghost");
        assert_eq!(button_variant_class("danger", false), "btn-danger");
        assert_eq!(button_variant_class("icon", false), "btn-outline btn-icon");
        assert_eq!(button_variant_class("with-icon", false), "btn-primary");
        // disabled/loading 保留对应 variant 类（弱化由 :disabled 规则承担），不产出灰底组合类。
        assert_eq!(button_variant_class("primary", true), "btn-primary");
        assert_eq!(button_variant_class("secondary", true), "btn-outline");
        assert_eq!(button_variant_class("ghost", true), "btn-ghost");
        assert_eq!(button_variant_class("danger", true), "btn-danger");
        assert_eq!(button_variant_class("icon", true), "btn-outline btn-icon");
        assert_eq!(button_variant_class("with-icon", true), "btn-primary");
        // 契约名锁定：输出类只能是已定义的 btn-* 集合，不得出现 Tailwind 类或未定义占位类。
        for variant in [
            "primary",
            "secondary",
            "ghost",
            "danger",
            "icon",
            "with-icon",
        ] {
            for class in button_variant_class(variant, false).split_whitespace() {
                assert!(
                    matches!(
                        class,
                        "btn-primary" | "btn-outline" | "btn-ghost" | "btn-danger" | "btn-icon"
                    ),
                    "variant {variant} 输出未定义的类 {class}"
                );
            }
        }
    }

    #[test]
    fn form_control_guards_block_disabled_and_readonly_states() {
        assert!(button_click_blocked(true, false));
        assert!(button_click_blocked(false, true));
        assert!(button_click_blocked(true, true));
        assert!(!button_click_blocked(false, false));

        assert!(input_event_blocked(true, false));
        assert!(input_event_blocked(false, true));
        assert!(!input_event_blocked(false, false));

        assert!(select_change_blocked(true, false));
        assert!(select_change_blocked(false, true));
        assert!(!select_change_blocked(false, false));

        assert!(toggle_event_blocked(true));
        assert!(!toggle_event_blocked(false));
        assert!(action_blocked(true));
        assert!(!action_blocked(false));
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

    #[test]
    fn weekday_sunday_leap_day_and_century_boundaries() {
        // weekday 实现 (form.rs:985-995)：Zeller 式偏移公式，返回值 0=周日..6=周六；
        // 1/2 月先 year-=1（988-990）。期望经独立历法核对（非由公式反推）：
        // 2023-01-01 是周日 -> 0（2026-12-08 周二=2 的既有用例未覆盖 0 端）。
        assert_eq!(weekday(2023, 1, 1), 0);
        // 闰年 2 月 29 日：2024-02-29 是周四 -> 4，走 year-=1 分支（month<3）。
        assert_eq!(weekday(2024, 2, 29), 4);
        // 闰日次日 3 月不再减年：2024-03-01 是周五 -> 5，与闰日连读锁住偏移表分界。
        assert_eq!(weekday(2024, 3, 1), 5);
        // 400 年整世纪闰年：2000-02-29 是周二 -> 2（year/400 项生效）。
        assert_eq!(weekday(2000, 2, 29), 2);
        // 100 年整世纪非闰年：1900-03-01 是周四 -> 4（year/100 项扣减）。
        assert_eq!(weekday(1900, 3, 1), 4);
    }

    #[test]
    fn heatmap_level_small_max_truncation() {
        // 实现 (data.rs:331-336)：max.max(1) 后 value.clamp(0,max)，再 (value*4/max) 整除。
        // max=100 的四分位已覆盖；小 max=3 时整除截断给出非整齐档位：1*4/3=1、2*4/3=2、3*4/3=4。
        assert_eq!(heatmap_level(1, 3), 1);
        assert_eq!(heatmap_level(2, 3), 2);
        assert_eq!(heatmap_level(3, 3), 4);
        assert_eq!(heatmap_level(0, 3), 0);
    }

    #[test]
    fn sparkline_points_zero_size_negative_series_and_odd_single() {
        // 单点分支 (data.rs:224-225) 用 {} 而非 {:.2}：奇数高 5.0 的中线输出 2.5 原样。
        assert_eq!(sparkline_points(&[7.0], 10.0, 5.0), "0,2.5 10,2.5");
        // 全负序列：min=-10 max=-2，y 公式 (247) 首点贴底 20.00、末点贴顶 0.00。
        assert_eq!(
            sparkline_points(&[-10.0, -2.0], 100.0, 20.0),
            "0.00,20.00 100.00,0.00"
        );
        // 零宽高：x/y 乘零后全部塌到原点，两点均 0.00,0.00（246-248 无除零）。
        assert_eq!(
            sparkline_points(&[1.0, 2.0], 0.0, 0.0),
            "0.00,0.00 0.00,0.00"
        );
    }

    #[test]
    fn metric_ring_percent_exact_fraction_and_clamp_to_half_max() {
        // 实现 (data.rs:630-634)：max.max(1)、value.clamp(0,max) 后 value/max*100。
        assert_eq!(metric_ring_percent(3, 8), 37.5);
        assert_eq!(metric_ring_percent(1, 4), 25.0);
        // value 超过 max 时先 clamp 到 max（非溢出截断）：MAX 对 MAX/2 仍为 100.0。
        assert_eq!(metric_ring_percent(u32::MAX, u32::MAX / 2), 100.0);
    }

    #[test]
    fn pagination_items_clamps_page_total_and_min_visible() {
        // 实现 (nav.rs:71-107)：total.max(1)、page.clamp(1,total)、target=max_visible.max(3)。
        // total=0 被提升为 1，单页直出（74-75 分支）。
        assert_eq!(pagination_items(0, 0, 5), vec![Some(1)]);
        // page 超界 clamp 到 total=5，且 total<=max_visible 时全量输出。
        assert_eq!(
            pagination_items(99, 5, 5),
            (1..=5).map(Some).collect::<Vec<_>>()
        );
        // max_visible=0 -> target=3：selected={1,5}，补 page+1=2（87-89），与既有 max_visible=4 用例不同。
        assert_eq!(
            pagination_items(1, 5, 0),
            vec![Some(1), Some(2), None, Some(5)]
        );
        // 末页：page<total 不成立（87）不补 page+1，靠填 candidate 补 4 -> [1,None,4,5]。
        assert_eq!(
            pagination_items(5, 5, 3),
            vec![Some(1), None, Some(4), Some(5)]
        );
        // 中间页 target=3 时 selected={1,3,5} 不再扩散，两侧各一省略号。
        assert_eq!(
            pagination_items(3, 5, 3),
            vec![Some(1), None, Some(3), None, Some(5)]
        );
    }

    #[test]
    fn wrapping_index_multi_step_single_and_empty() {
        // 实现 (nav.rs:380-387)：len==0 恒 0；否则 (current+delta).rem_euclid(len)。
        assert_eq!(wrapping_index(0, 0, -1), 0);
        assert_eq!(wrapping_index(0, 3, 7), 1);
        assert_eq!(wrapping_index(5, 3, -7), 1);
        assert_eq!(wrapping_index(2, 5, -3), 4);
        // len=1 时 rem_euclid(1) 恒 0；current 本身越界也只按模归一。
        assert_eq!(wrapping_index(0, 1, -5), 0);
        assert_eq!(wrapping_index(10, 3, 0), 1);
    }

    #[test]
    fn unified_diff_lines_greedy_pairing_and_identical() {
        // 实现 (data.rs:495-521) 是逐行对齐的贪心配对（非 LCS 最小 diff）：
        // 不等时每轮各消费一行 old/new（510-517），故换序两行成 -a +b -b +a。
        assert_eq!(
            unified_diff_lines("a\nb", "b\na"),
            vec![
                ("-".to_string(), "a".to_string()),
                ("+".to_string(), "b".to_string()),
                ("-".to_string(), "b".to_string()),
                ("+".to_string(), "a".to_string()),
            ]
        );
        // 完全相同：逐行 context，无增删。
        assert_eq!(
            unified_diff_lines("a\nb", "a\nb"),
            vec![
                (" ".to_string(), "a".to_string()),
                (" ".to_string(), "b".to_string()),
            ]
        );
        // 中间插入新行 b 时，贪心先把 c 记为删除再把 c 记为新增（末尾 +c）。
        assert_eq!(
            unified_diff_lines("a\nc", "a\nb\nc"),
            vec![
                (" ".to_string(), "a".to_string()),
                ("-".to_string(), "c".to_string()),
                ("+".to_string(), "b".to_string()),
                ("+".to_string(), "c".to_string()),
            ]
        );
    }

    #[test]
    fn markdown_blocks_trimmed_markers_and_reopened_fence() {
        // 实现 (data.rs:425-465) 先 trim 整行（442）再 strip 前缀（446-456）：
        // "# " trim 后为 "#" 不再匹配 "# "，回退 Paragraph；"- " 同理回退 Paragraph("-")。
        assert_eq!(
            markdown_blocks("# \n- "),
            vec![
                MarkdownBlock::Paragraph("#".to_string()),
                MarkdownBlock::Paragraph("-".to_string()),
            ]
        );
        // 段落文本为 trim 后结果（458）：首尾空白去除，内部空格保留。
        assert_eq!(
            markdown_blocks("  hello  world  "),
            vec![MarkdownBlock::Paragraph("hello  world".to_string())]
        );
        // 围栏可重开（430-436 toggle）：闭合后段落正常解析，再次开围栏收第二段代码；
        // 带前导空白的围栏行（trim_start starts_with ```）同样开关。
        assert_eq!(
            markdown_blocks("```\na\n```\nmid\n  ```\nb\n```"),
            vec![
                MarkdownBlock::Code("a".to_string()),
                MarkdownBlock::Paragraph("mid".to_string()),
                MarkdownBlock::Code("b".to_string()),
            ]
        );
    }
    #[test]
    fn sparkline_points_empty_is_empty_string() {
        // data.rs:221-223 values.is_empty() early return before single-point branch.
        assert_eq!(sparkline_points(&[], 100.0, 20.0), String::new());
    }

    #[test]
    fn unified_diff_lines_both_empty_is_empty() {
        // data.rs:495-521 both .lines() empty -> loop never runs.
        assert_eq!(unified_diff_lines("", ""), Vec::<(String, String)>::new());
        // "\n".lines() yields one empty line, so identical empties are one context line.
        assert_eq!(
            unified_diff_lines("\n", "\n"),
            vec![(" ".to_string(), String::new())]
        );
    }

    #[test]
    fn days_in_month_invalid_month_falls_to_30() {
        // form.rs:975-985 match arms: 0/13 fall to `_ => 30` (no panic).
        assert_eq!(days_in_month(2026, 0), 30);
        assert_eq!(days_in_month(2026, 13), 30);
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2023, 2), 28);
    }

    #[test]
    fn shift_month_negative_delta_crosses_year() {
        // form.rs:997-1006 div_euclid/rem_euclid keeps month in 1..=12.
        assert_eq!(shift_month("2026-01", -1), "2025-12");
        assert_eq!(shift_month("2026-12", 1), "2027-01");
        assert_eq!(shift_month("2026-06", 0), "2026-06");
    }

    #[test]
    fn credit_card_brand_single_three_and_empty_fallback() {
        // form.rs:1070-1089: "3" alone has no nth(1) -> not Amex -> Card;
        // empty/non-digit also Card; "34" is Amex.
        assert_eq!(credit_card_brand("3"), "Card");
        assert_eq!(credit_card_brand(""), "Card");
        assert_eq!(credit_card_brand("no-digits"), "Card");
        assert_eq!(credit_card_brand("34"), "Amex");
        assert_eq!(credit_card_brand("37"), "Amex");
        assert_eq!(credit_card_brand("35"), "Card");
    }

    #[test]
    fn pagination_items_page_zero_clamps_to_first() {
        // nav.rs:73 page.clamp(1,total): 0 -> 1 (distinct from total=0 case).
        assert_eq!(
            pagination_items(0, 5, 5),
            vec![Some(1), Some(2), Some(3), Some(4), Some(5)]
        );
        // page=0,total=1,max_visible=0 -> total<=max fails (1<=0 false), target=3 path still [1].
        assert_eq!(pagination_items(0, 1, 0), vec![Some(1)]);
    }

    #[test]
    fn replace_otp_character_multi_char_takes_last() {
        // form.rs:775-789 incoming.chars().last() wins.
        assert_eq!(replace_otp_character("12", 0, "ab"), "b2");
        assert_eq!(replace_otp_character("", 2, "x9"), "  9");
    }

    #[test]
    fn password_strength_score_zero_min_length_scores_nonempty() {
        // form.rs:830-851 min_length=0: count>=0 holds (+1), count>=4 fails for "a";
        // no upper/digit/symbol -> 1 point, clamped [1,4] stays 1.
        assert_eq!(password_strength_score("a", 0), 1);
        assert_eq!(password_strength_score("", 0), 0);
    }

    #[test]
    fn metric_ring_percent_max_zero_clamps_to_one() {
        // data.rs:630-634 max.max(1): (0,0)->0/1*100=0, (5,0)->clamped value 1 ->100.
        assert_eq!(metric_ring_percent(0, 0), 0.0);
        assert_eq!(metric_ring_percent(5, 0), 100.0);
    }

    // ---- 深水区补强（form.rs 状态切换与非法输入，2026-12 增补） ----

    #[test]
    fn apply_bounds_single_bound_and_i64_extremes() {
        // form.rs:632-635 apply_bounds 仅一界/无界与极值：旧例只覆盖双界+无界。
        assert_eq!(apply_bounds(-5, Some(0), None), 0, "仅 min 时下限生效");
        assert_eq!(apply_bounds(5, None, Some(3)), 3, "仅 max 时上限生效");
        assert_eq!(apply_bounds(i64::MIN, None, None), i64::MIN);
        assert_eq!(apply_bounds(i64::MAX, Some(0), None), i64::MAX);
        assert_eq!(apply_bounds(7, Some(7), Some(7)), 7, "min==max 锁值");
    }

    #[test]
    fn replace_otp_character_unicode_index_by_char_not_byte() {
        // form.rs:775-789 按 chars() Vec 索引：多字节字符占一格，byte 实现会错位/ panic。
        assert_eq!(replace_otp_character("aé", 1, "ß"), "aß");
        assert_eq!(replace_otp_character("éx", 0, ""), " x");
        // incoming 取最后一个 char（含多字节）："aß" -> 只落 ß。
        assert_eq!(replace_otp_character("", 1, "aß"), " ß");
    }

    #[test]
    fn password_strength_score_length_tiers_and_clamp_upper() {
        // form.rs:830-851 双长度档（>=min 与 >=min+4 各 +1），五项满分 5 被 clamp(1,4) 截到 4。
        // 仅达 min 档：9 字符全小写 -> 长度1 (+符号0) =1。
        assert_eq!(password_strength_score("abcdefghi", 8), 1);
        // 达 min+4 档且含大小写+数字+符号 = 2(长度)+1+1+1=5 -> clamp 4。
        assert_eq!(password_strength_score("Abcdefghijk1!", 8), 4);
        // 恰 min+3（11 字符）只得长度第一档：8..11 字符 abAB1! -> 长度1+大小写1+数字1+符号1=4 已满，改用纯小写锁档。
        assert_eq!(
            password_strength_score("abcdefghijk", 8),
            1,
            "11 字符未达 min+4=12"
        );
        assert_eq!(
            password_strength_score("abcdefghijkl", 8),
            2,
            "12 字符达 min+4 两档"
        );
        // min_length 极大 saturating_add 防溢出：usize::MAX 下长度项恒不达，但符号项仍计 1。
        assert_eq!(password_strength_score("a!", usize::MAX), 1);
    }

    #[test]
    fn parse_month_rejects_leading_signs_spaces_and_extra_segment() {
        // form.rs:961-969 parse::<i32/u32> 对 '+'/' ' 的行为与段数校验：旧例未覆盖带符号/年份溢出。
        assert_eq!(parse_month("2026- 1"), None, "月份带空格 parse 失败");
        assert_eq!(parse_month("2026 -1"), None);
        assert_eq!(
            parse_month(String::from("99999999999-1").as_str()),
            None,
            "年份溢出 i32"
        );
        // 负年份可解析（i32）且月份合法 -> Some：锁住与 shift_month 的 div_euclid 配合。
        assert!(
            parse_month("-2026-12").is_none(),
            "首段空（split '-' 首元为\"\") parse 失败 -> None"
        );
        assert_eq!(parse_month("0-1"), Some((0, 1)));
    }

    #[test]
    fn shift_month_large_delta_and_negative_year_format() {
        // form.rs:997-1006 div_euclid/rem_euclid：大跨度 delta 与 0 年格式化 {:04}。
        assert_eq!(shift_month("2026-06", 120), "2036-06");
        assert_eq!(shift_month("2026-06", -120), "2016-06");
        assert_eq!(shift_month("2026-01", -13), "2024-12");
        assert_eq!(shift_month("0001-01", -1), "0000-12");
    }

    #[test]
    fn credit_card_brand_prefix_boundaries_beyond_common_networks() {
        // form.rs:1070-1087 仅首位数字分发：5x/6x 即便短串也命中，2x（JCB 等）落 Card。
        assert_eq!(credit_card_brand("5"), "Mastercard");
        assert_eq!(credit_card_brand("6"), "Discover");
        assert_eq!(credit_card_brand("4"), "Visa");
        assert_eq!(credit_card_brand("2221"), "Card", "2 开头无专用分支");
        assert_eq!(credit_card_brand("--"), "Card", "无数字过滤后空串走回退");
        // 含分隔符/空格先过滤数字再判首位。
        assert_eq!(credit_card_brand(" 5-1 "), "Mastercard");
    }
}
