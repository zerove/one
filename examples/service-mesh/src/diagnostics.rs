use dioxus::prelude::*;

use crate::web_ui::{WebSubnav, WebTab};

/// 构建产物与全栈性能诊断面板（one 构建与诊断面板 / Web 构建诊断）。
#[component]
pub fn BuildDiagnostics() -> Element {
    let mut run_state = use_signal(|| "就绪：尚未运行体检".to_string());
    let mut last_action = use_signal(|| "等待操作".to_string());
    let mut result = use_signal(|| "未运行".to_string());

    rsx! {
        main { class: "build-diagnostics",
            WebSubnav { active: WebTab::Diagnostics }
            div { class: "diag-header",
                div {
                    span { class: "mono", "one doctor --web --wasm" }
                    h1 { "Web 端构建与 SSR 诊断" }
                    p { "在线评估 WebAssembly 产物分包体积、首屏水合耗时与 #[server] 边缘节点响应。" }
                }
                div { class: "web-portal-nav-actions",
                    span { class: "badge", "wasm32-unknown-unknown" }
                    button {
                        id: "diag-server-action-btn",
                        class: "btn-primary",
                        r#type: "button",
                        onclick: move |_| {
                            result.set("通过（sample）".to_string());
                            run_state.set("体检完成：4/4 检查通过".to_string());
                            last_action.set("最近动作：#[server] 运行体检 · 耗时 1.2s（sample）".to_string());
                        },
                        "运行全端体检"
                    }
                }
            }

            section { class: "kpi-grid",
                article { class: "card kpi",
                    span { class: "field-label", "WASM Gzip 体积" }
                    span { class: "kpi-value", "1.42 MB" }
                    span { class: "kpi-note", "wasm-opt -Oz 已启用" }
                }
                article { class: "card kpi",
                    span { class: "field-label", "SSR 首屏水合" }
                    span { class: "kpi-value", "18 ms" }
                    span { class: "kpi-note", "Streaming HTML" }
                }
                article { class: "card kpi",
                    span { class: "field-label", "#[server] RPC P99" }
                    span { class: "kpi-value", "8.6 ms" }
                    span { class: "kpi-note", "Axum + SQLite WAL" }
                }
                article { class: "card kpi",
                    span { class: "field-label", "31 类核心 + extended 原语测试" }
                    span { class: "kpi-value", "100%" }
                    span { class: "kpi-note", "64/64 用例通过" }
                }
            }

            section { class: "diag-grid",
                article { class: "card",
                    div { class: "kpi-head",
                        h2 { "WASM 产物分包占比" }
                        span { class: "badge", "release" }
                    }
                    table { class: "table",
                        tbody {
                            tr { td { "dioxus-web + dioxus-primitives" } td { class: "mono", "620 KB" } }
                            tr { td { "one-ui (31 类核心 + extended 组件与图标)" } td { class: "mono", "380 KB" } }
                            tr { td { "业务逻辑与 serde_json" } td { class: "mono", "420 KB" } }
                        }
                    }
                }
                article { class: "card",
                    div { class: "kpi-head",
                        h2 { "#[server] 端点健康度" }
                        span { class: "badge", "sample" }
                    }
                    table { class: "table",
                        thead { tr { th { "函数名" } th { "平均耗时" } th { "状态" } } }
                        tbody {
                            tr { td { class: "mono", "save_task" } td { class: "mono", "6.2 ms" } td { span { class: "badge", "200 OK" } } }
                            tr { td { class: "mono", "deploy_target" } td { class: "mono", "11.4 ms" } td { span { class: "badge", "200 OK" } } }
                            tr { td { class: "mono", "stream_kb_rag" } td { class: "mono", "18.0 ms" } td { span { class: "badge", "SSE Live" } } }
                        }
                    }
                }
            }

            section { class: "diag-grid",
                article { class: "card",
                    h2 { "构建建议" }
                    ul { class: "menu-sm",
                        li { class: "menu-item", "启用 release + wasm-opt -Oz" }
                        li { class: "menu-item", "按路由拆分重组件与文档页" }
                        li { class: "menu-item", "对 #[server] 端点做超时与幂等保护" }
                    }
                }
                article { class: "card",
                    h2 { "诊断状态" }
                    p { class: "kpi-note", "结果：{result}" }
                    p { class: "kpi-note", "{last_action}" }
                    p { class: "diag-status", "{run_state}" }
                    p { class: "kpi-note", "说明：当前面板展示样例指标；接入真实构建产物与服务端探针后可替换为实时数据。" }
                }
            }
        }
    }
}
