use dioxus::prelude::*;

fn push_log(logs: &mut Signal<Vec<String>>, counter: &mut Signal<usize>, message: impl Into<String>) {
    let index = {
        let mut value = counter.write();
        *value += 1;
        *value
    };
    logs.write().push(format!("#{index:03} {}", message.into()));
}

fn row_shift_px(from_index: Option<usize>, to_index: Option<usize>, original_index: usize) -> i32 {
    match (from_index, to_index) {
        (Some(from), Some(to)) if from != to => {
            if original_index == from {
                0
            } else if from < to && original_index > from && original_index <= to {
                -40
            } else if from > to && original_index >= to && original_index < from {
                40
            } else {
                0
            }
        }
        _ => 0,
    }
}

fn reorder_items(items: &mut Vec<String>, from_index: usize, to_index: usize) {
    if from_index >= items.len() || to_index >= items.len() || from_index == to_index {
        return;
    }
    let item = items.remove(from_index);
    items.insert(to_index, item);
}

#[component]
pub fn DragDropRepro() -> Element {
    let mut event_log = use_signal(Vec::<String>::new);
    let mut log_counter = use_signal(|| 0usize);

    let mut show_inbox_target = use_signal(|| false);
    let mut inbox_hovered = use_signal(|| false);
    let mut enable_inbox_transform = use_signal(|| true);
    let mut use_js_inbox_target = use_signal(|| false);

    let mut dragged_tag_index = use_signal(|| None::<usize>);
    let mut drag_target_tag_index = use_signal(|| None::<usize>);
    let mut tag_items = use_signal(|| {
        vec![
            "this is a test".to_string(),
            "this is a test".to_string(),
            "this is a test".to_string(),
            "this is a test".to_string(),
            "this is a test".to_string(),
        ]
    });

    let dragged_index = dragged_tag_index();
    let target_index = drag_target_tag_index();
    let tag_snapshot = tag_items.read().clone();
    let log_snapshot = event_log.read().clone();

    use_effect(move || {
        let _log_len = event_log.read().len();
        spawn(async move {
            let _ = document::eval(
                r#"const log = document.getElementById('event-log'); if (log) { log.scrollTop = log.scrollHeight; }"#,
            )
            .await;
        });
    });

    use_effect(move || {
        let mut event_log = event_log;
        let mut log_counter = log_counter;
        spawn(async move {
            let eval_str = r#"
                if (!window.__reproLogBridgeInstalled) {
                    window.__reproLogBridgeInstalled = true;
                    window.addEventListener('repro-log', (event) => {
                        dioxus.send(event.detail);
                    });
                }
            "#;
            let mut eval = document::eval(eval_str);
            loop {
                let message = match eval.recv::<String>().await {
                    Ok(message) => message,
                    Err(_) => break,
                };
                push_log(&mut event_log, &mut log_counter, message);
            }
        });
    });

    let inbox_target_style = if show_inbox_target() && inbox_hovered() && enable_inbox_transform() {
        "position: fixed; left: 20px; bottom: 20px; z-index: 50; display: flex; width: 56px; height: 56px; align-items: center; justify-content: center; border-radius: 9999px; border: 1px solid #f2f4f7; background: white; color: #5f6872; box-shadow: 0 10px 15px -3px rgba(15, 23, 42, 0.16), 0 4px 6px -4px rgba(15, 23, 42, 0.12); transition: all 200ms ease-out; opacity: 1; transform: scale(1.5); pointer-events: auto;"
    } else if show_inbox_target() {
        "position: fixed; left: 20px; bottom: 20px; z-index: 50; display: flex; width: 56px; height: 56px; align-items: center; justify-content: center; border-radius: 9999px; border: 1px solid #f2f4f7; background: white; color: #5f6872; box-shadow: 0 10px 15px -3px rgba(15, 23, 42, 0.16), 0 4px 6px -4px rgba(15, 23, 42, 0.12); transition: all 200ms ease-out; opacity: 1; transform: scale(1); pointer-events: auto;"
    } else {
        "position: fixed; left: 20px; bottom: 20px; z-index: 50; display: flex; width: 56px; height: 56px; align-items: center; justify-content: center; border-radius: 9999px; border: 1px solid #f2f4f7; background: white; color: #5f6872; box-shadow: 0 10px 15px -3px rgba(15, 23, 42, 0.16), 0 4px 6px -4px rgba(15, 23, 42, 0.12); transition: all 200ms ease-out; opacity: 0; transform: scale(0.95); pointer-events: none;"
    };

    let js_inbox_create = format!(
        r#"
        (() => {{
            const existing = document.getElementById('js-inbox-target');
            if (existing) existing.remove();
            const button = document.createElement('button');
            button.id = 'js-inbox-target';
            button.title = 'Drop target';
            button.style.cssText = `position: fixed; left: 20px; bottom: 20px; z-index: 50; display: flex; width: 56px; height: 56px; align-items: center; justify-content: center; border-radius: 9999px; border: 1px solid #f2f4f7; background: white; color: #5f6872; box-shadow: 0 10px 15px -3px rgba(15, 23, 42, 0.16), 0 4px 6px -4px rgba(15, 23, 42, 0.12); transition: all 200ms ease-out; opacity: 1; transform: scale(1); pointer-events: auto;`;
            button.innerHTML = `<svg fill="none" height="24" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2" viewBox="0 0 24 24" width="24" xmlns="http://www.w3.org/2000/svg" style="pointer-events:none;width:24px;height:24px;"><polyline points="22 12 16 12 14 15 10 15 8 12 2 12"></polyline><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"></path></svg>`;

            const dispatchLog = (message) => window.dispatchEvent(new CustomEvent('repro-log', {{ detail: message }}));
            const hoverTransform = {hover_transform};

            button.addEventListener('dragenter', (event) => {{
                event.preventDefault();
                event.stopPropagation();
                if (hoverTransform) {{
                    button.style.transform = 'scale(1.5)';
                }}
                dispatchLog('js inbox target dragenter');
            }});
            button.addEventListener('dragover', (event) => {{
                event.preventDefault();
                event.stopPropagation();
            }});
            button.addEventListener('dragleave', (event) => {{
                event.preventDefault();
                event.stopPropagation();
                button.style.transform = 'scale(1)';
                dispatchLog('js inbox target dragleave');
            }});
            button.addEventListener('drop', (event) => {{
                event.preventDefault();
                event.stopPropagation();
                button.style.transform = 'scale(1)';
                dispatchLog('js inbox target drop');
            }});
            document.body.appendChild(button);
            dispatchLog('js inbox target mounted');
        }})()
        "#,
        hover_transform = if enable_inbox_transform() { "true" } else { "false" }
    );

    let block_rows = vec![
        (0usize, "this is a test", "title"),
        (1, "this is a test", "normal"),
        (1, "this is a test", "task"),
        (2, "this is a test", "normal"),
        (2, "this is a test", "normal"),
        (2, "this is a test", "deadline"),
        (1, "this is a test", "normal"),
        (1, "this is a test", "normal"),
        (1, "this is a test", "normal"),
        (1, "this is a test", "reference"),
        (1, "this is a test", "reference"),
        (1, "this is a test", "normal"),
        (2, "this is a test", "muted"),
        (1, "this is a test", "normal"),
        (2, "this is a test", "muted"),
        (3, "this is a test", "muted"),
    ];

    rsx! {
        document::Title { "Dioxus Drag and Drop Repro" }

        main {
            style: "min-height: 100vh; background: #f9fafb; color: #1f2937; font-family: 'SF Pro Text', 'Segoe UI', sans-serif;",
            div {
                style: "display: flex; flex-direction: column; height: 100dvh; opacity: 1;",
                nav {
                    style: "position: relative; display: flex; align-items: center; padding: 8px; background: oklch(98.5% 0.002 247.839); border-bottom: 1px solid #f2f4f7;",
                    div {
                        style: "display: flex; gap: 4px; align-items: center;",
                        for icon in 0..3 {
                            button {
                                key: "nav-left-{icon}",
                                style: "border: 0; background: transparent; padding: 0; color: currentColor;",
                                svg {
                                    fill: "none",
                                    xmlns: "http://www.w3.org/2000/svg",
                                    stroke: "currentColor",
                                    stroke_width: "1.5",
                                    view_box: "0 0 24 24",
                                    width: "24",
                                    height: "24",
                                    class: "w-6 h-6",
                                    if icon == 0 {
                                        path { stroke_linejoin: "round", stroke_linecap: "round", d: "M3.75 6.75h16.5M3.75 12h16.5m-16.5 5.25h16.5" }
                                    }
                                    if icon == 1 {
                                        path { stroke_linecap: "round", stroke_linejoin: "round", d: "m21 21-5.197-5.197m0 0A7.5 7.5 0 1 0 5.196 5.196a7.5 7.5 0 0 0 10.607 10.607Z" }
                                    }
                                    if icon == 2 {
                                        path { stroke_linejoin: "round", stroke_linecap: "round", d: "M12 3c2.755 0 5.455.232 8.083.678.533.09.917.556.917 1.096v1.044a2.25 2.25 0 0 1-.659 1.591l-5.432 5.432a2.25 2.25 0 0 0-.659 1.591v2.927a2.25 2.25 0 0 1-1.244 2.013L9.75 21v-6.568a2.25 2.25 0 0 0-.659-1.591L3.659 7.409A2.25 2.25 0 0 1 3 5.818V4.774c0-.54.384-1.006.917-1.096A48.32 48.32 0 0 1 12 3Z" }
                                    }
                                }
                            }
                        }
                    }

                    div {
                        style: "flex: 1 1 0%; display: flex; align-items: center; justify-content: center; font-size: 0.875rem;",
                        div {
                            style: "display: flex; align-items: center; gap: 8px; border-radius: 6px; border: 1px solid #eceff9; background: #eef1f7; padding: 4px 8px;",
                            div {
                                style: "display: flex; align-items: center; gap: 6px;",
                                svg {
                                    xmlns: "http://www.w3.org/2000/svg",
                                    stroke_width: "1.5",
                                    view_box: "0 0 24 24",
                                    stroke: "currentColor",
                                    width: "16",
                                    height: "16",
                                    style: "color: #d1d5db; fill: #d1d5db;",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M11.48 3.499a.562.562 0 0 1 1.04 0l2.125 5.111a.563.563 0 0 0 .475.345l5.518.442c.499.04.701.663.321.988l-4.204 3.602a.563.563 0 0 0-.182.557l1.285 5.385a.562.562 0 0 1-.84.61l-4.725-2.885a.562.562 0 0 0-.586 0L6.982 20.54a.562.562 0 0 1-.84-.61l1.285-5.386a.562.562 0 0 0-.182-.557l-4.204-3.602a.562.562 0 0 1 .321-.988l5.518-.442a.563.563 0 0 0 .475-.345L11.48 3.5Z" }
                                }
                                span { style: "color: #9ca3af;", "0m" }
                            }
                        }
                    }

                    div {
                        style: "display: flex; align-items: center;",
                        for icon in 0..6 {
                            button {
                                key: "nav-right-{icon}",
                                style: "border: 0; background: transparent; padding: 0; color: #cbd5e1; margin-left: 4px;",
                                svg {
                                    fill: "none",
                                    xmlns: "http://www.w3.org/2000/svg",
                                    stroke: "currentColor",
                                    stroke_width: "1.5",
                                    view_box: "0 0 24 24",
                                    width: "24",
                                    height: "24",
                                    class: "w-6 h-6",
                                    if icon == 0 {
                                        path { d: "m2.25 12 8.954-8.955c.44-.439 1.152-.439 1.591 0L21.75 12M4.5 9.75v10.125c0 .621.504 1.125 1.125 1.125H9.75v-4.875c0-.621.504-1.125 1.125-1.125h2.25c.621 0 1.125.504 1.125 1.125V21h4.125c.621 0 1.125-.504 1.125-1.125V9.75M8.25 21h8.25", stroke_linejoin: "round", stroke_linecap: "round" }
                                    }
                                    if icon == 1 {
                                        path { d: "M8 2v4" }
                                        path { d: "M16 2v4" }
                                        rect { height: "18", rx: "2", width: "18", x: "3", y: "4" }
                                        path { d: "M3 10h18" }
                                    }
                                    if icon == 2 {
                                        path { stroke_linejoin: "round", stroke_linecap: "round", d: "M9 15 3 9m0 0 6-6M3 9h12a6 6 0 0 1 0 12h-3" }
                                    }
                                    if icon == 3 {
                                        path { stroke_linecap: "round", stroke_linejoin: "round", d: "m15 15 6-6m0 0-6-6m6 6H9a6 6 0 0 0 0 12h3" }
                                    }
                                    if icon == 4 {
                                        path { stroke_linecap: "round", stroke_linejoin: "round", d: "M10.5 19.5 3 12m0 0 7.5-7.5M3 12h18" }
                                    }
                                    if icon == 5 {
                                        path { stroke_linejoin: "round", stroke_linecap: "round", d: "M13.5 4.5 21 12m0 0-7.5 7.5M21 12H3" }
                                    }
                                }
                            }
                        }
                    }

                    if !use_js_inbox_target() {
                        button {
                            title: "this is a test",
                            style: "{inbox_target_style}",
                            ondragover: move |event| {
                                event.prevent_default();
                                event.stop_propagation();
                            },
                            ondragenter: move |event| {
                                event.prevent_default();
                                event.stop_propagation();
                                inbox_hovered.set(true);
                                push_log(&mut event_log, &mut log_counter, "rust inbox target dragenter");
                            },
                            ondragleave: move |event| {
                                event.prevent_default();
                                event.stop_propagation();
                                inbox_hovered.set(false);
                                push_log(&mut event_log, &mut log_counter, "rust inbox target dragleave");
                            },
                            ondrop: move |event| {
                                event.prevent_default();
                                event.stop_propagation();
                                show_inbox_target.set(false);
                                inbox_hovered.set(false);
                                push_log(&mut event_log, &mut log_counter, "rust inbox target drop");
                            },
                            svg {
                                fill: "none",
                                height: "24",
                                stroke: "currentColor",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                stroke_width: "2",
                                view_box: "0 0 24 24",
                                width: "24",
                                xmlns: "http://www.w3.org/2000/svg",
                                style: "pointer-events: none; width: 24px; height: 24px;",
                                polyline { points: "22 12 16 12 14 15 10 15 8 12 2 12" }
                                path { d: "M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z" }
                            }
                        }
                    }

                    button {
                        title: "Add block",
                        draggable: "true",
                        style: "position: fixed; right: 20px; bottom: 20px; z-index: 50; display: flex; width: 56px; height: 56px; align-items: center; justify-content: center; border-radius: 9999px; border: 1px solid #f2f4f7; background: white; color: #5f6872; box-shadow: 0 10px 15px -3px rgba(15, 23, 42, 0.16), 0 4px 6px -4px rgba(15, 23, 42, 0.12);",
                        ondragstart: move |event| {
                            event.stop_propagation();
                            if use_js_inbox_target() {
                                spawn({
                                    let js_inbox_create = js_inbox_create.clone();
                                    let mut event_log = event_log;
                                    let mut log_counter = log_counter;
                                    async move {
                                        let _ = document::eval(&js_inbox_create).await;
                                        push_log(&mut event_log, &mut log_counter, "js inbox target create requested");
                                    }
                                });
                            } else {
                                show_inbox_target.set(true);
                                inbox_hovered.set(false);
                            }
                            push_log(&mut event_log, &mut log_counter, "floating add button dragstart");
                        },
                        ondragend: move |event| {
                            event.stop_propagation();
                            if use_js_inbox_target() {
                                spawn({
                                    let mut event_log = event_log;
                                    let mut log_counter = log_counter;
                                    async move {
                                        let _ = document::eval(
                                            r#"const button = document.getElementById('js-inbox-target'); if (button) { button.remove(); }"#,
                                        )
                                        .await;
                                        push_log(&mut event_log, &mut log_counter, "js inbox target removed");
                                    }
                                });
                            } else {
                                show_inbox_target.set(false);
                                inbox_hovered.set(false);
                            }
                            push_log(&mut event_log, &mut log_counter, "floating add button dragend");
                        },
                        svg {
                            fill: "none",
                            height: "24",
                            stroke: "currentColor",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            stroke_width: "1.5",
                            view_box: "0 0 24 24",
                            width: "24",
                            xmlns: "http://www.w3.org/2000/svg",
                            circle { cx: "12", cy: "12", r: "10" }
                            path { d: "M8 12h8" }
                            path { d: "M12 8v8" }
                        }
                    }
                }

                div {
                    style: "border-top: 1px solid #f2f4f7; background: rgba(255,255,255,0.96); padding: 8px 12px;",
                    div {
                        style: "display: flex; align-items: center; justify-content: space-between; margin-bottom: 8px;",
                        strong { "Event log" }
                        div {
                            style: "display: inline-flex; align-items: center; gap: 8px; flex-wrap: wrap; justify-content: flex-end;",
                            label {
                                style: "display: inline-flex; align-items: center; gap: 8px; font-size: 12px; color: #607084;",
                                input {
                                    r#type: "checkbox",
                                    checked: enable_inbox_transform(),
                                    onchange: move |event| enable_inbox_transform.set(event.checked())
                                }
                                "Drop target transform"
                            }
                            label {
                                style: "display: inline-flex; align-items: center; gap: 8px; font-size: 12px; color: #607084;",
                                input {
                                    r#type: "checkbox",
                                    checked: use_js_inbox_target(),
                                    onchange: move |event| {
                                        use_js_inbox_target.set(event.checked());
                                        if event.checked() {
                                            show_inbox_target.set(false);
                                            inbox_hovered.set(false);
                                        }
                                    }
                                }
                                "JS drop target"
                            }
                            button {
                                style: "border: 1px solid rgba(84, 99, 117, 0.18); border-radius: 12px; padding: 8px 12px; background: white; color: #1d2733; cursor: pointer;",
                                onclick: move |_| {
                                    event_log.set(Vec::new());
                                    log_counter.set(0);
                                },
                                "Clear"
                            }
                        }
                    }
                    div {
                        id: "event-log",
                        style: "max-height: 120px; overflow: auto; font: 12px/1.4 ui-monospace, 'SFMono-Regular', Menlo, monospace; color: #334155;",
                        if log_snapshot.is_empty() {
                            "No events yet."
                        } else {
                            for line in log_snapshot {
                                div { "{line}" }
                            }
                        }
                    }
                }

                div {
                    style: "display: flex; flex: 1 1 0%; overflow: auto;",
                    div {
                        style: "flex: 1 1 0%; overflow-y: auto;",
                        div {
                            style: "padding: 4px 4px 40px;",
                            div {
                                style: "margin-bottom: 4px;",
                                nav {
                                    aria_label: "Breadcrumb",
                                    ol {
                                        style: "display: flex; flex-wrap: wrap; list-style: none; padding-left: 0; margin: 0;",
                                        li { style: "padding: 2px; color: #9ca3af;", "this is a test" }
                                    }
                                }
                            }

                            for (index, (indent, title, kind)) in block_rows.iter().enumerate() {
                                {
                                    let margin_left = format!("{}px", if *indent == 0 { 0 } else { 5 + (indent * 20) });
                                    let title_style = match *kind {
                                        "title" => "font-size: 1.5rem; font-weight: 700; color: #111827;",
                                        "deadline" => "font-size: 14px; color: #111827;",
                                        "reference" => "font-size: 14px; color: grey;",
                                        "muted" => "font-size: 14px; color: #7a818b;",
                                        _ => "font-size: 14px; color: #111827;",
                                    };
                                    rsx! {
                                        div {
                                            key: "block-row-{index}",
                                            style: "position: relative; display: flex; align-items: flex-start; margin-left: {margin_left};",
                                            div {
                                                style: "width: 10px; height: 24px; flex: 0 0 auto;",
                                            }
                                            div {
                                                style: "display: flex; align-items: center; height: 24px; cursor: pointer; user-select: none; flex: 0 0 auto;",
                                                draggable: "true",
                                                svg {
                                                    view_box: "-100 -100 200 200",
                                                    width: "16",
                                                    height: "16",
                                                    circle { cx: "0", cy: "0", r: "40", style: "fill: #605d70; transition: all 100ms ease;" }
                                                }
                                            }
                                            div {
                                                style: "flex: 1 1 0%; border: 0; outline: none; background: transparent;",
                                                div {
                                                    style: "display: flex;",
                                                    div {
                                                        style: "flex-grow: 1;",
                                                        div {
                                                            style: "display: flex; width: 100%;",
                                                            div {
                                                                tabindex: "0",
                                                                style: "display: flex; width: 100%; background: transparent;",
                                                                div {
                                                                    style: "display: flex; width: 100%; align-items: flex-start;",
                                                                    div {
                                                                        style: "width: 100%; flex-grow: 1; border: 0; outline: none; white-space: pre-wrap; overflow-wrap: anywhere; cursor: text;",
                                                                        div {
                                                                            style: "{title_style}",
                                                                            if *kind == "reference" {
                                                                                span { "this is a test " }
                                                                                a { href: "#", style: "color: #0169cd; text-decoration: inherit; cursor: pointer;", "this is a test" }
                                                                            } else {
                                                                                "{title}"
                                                                            }
                                                                        }
                                                                        if *kind == "task" {
                                                                            div {
                                                                                style: "margin-top: 4px; display: inline-flex; flex-wrap: wrap; align-items: center; gap: 4px;",
                                                                                for (tag_index, item) in tag_snapshot.iter().enumerate() {
                                                                                    span {
                                                                                        key: "tag-pill-{index}-{tag_index}",
                                                                                        style: "display: inline-flex; align-items: center; border-radius: 9999px; background: #dbeafe; color: #1e40af; padding: 4px 8px; font-size: 12px; line-height: 1;",
                                                                                        "{item}"
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    if *kind == "title" {
                                                                        div { style: "margin-top: 0.4em; margin-left: 4px; display: flex; flex: none; align-items: center; justify-content: center; border-radius: 4px; border: 1px solid #dfe3ea; background: #e6e8ec; padding: 0 4px; font-size: 12px; color: #555962;", "this is a test" }
                                                                    }
                                                                    if *kind == "deadline" {
                                                                        div { style: "margin-top: 0.4em; margin-left: 4px; display: flex; flex: none; align-items: center; justify-content: center; border-radius: 4px; border: 1px dashed #b1b5be; background: #e6e8ec; padding: 0 4px; font-size: 12px; color: #555962;", "this is a test" }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            div {
                                style: "margin-top: 48px; border-top: 1px solid #f2f4f7; padding-top: 12px;",
                                h2 { style: "margin: 0 0 8px; font-size: 16px; font-weight: 700;", "Tag Picker Repro" }
                                div {
                                    style: "display: grid; gap: 8px; border-radius: 12px; background: rgba(80, 156, 255, 0.05); padding: 8px;",
                                    ondragover: move |event| {
                                        event.prevent_default();
                                        event.stop_propagation();
                                    },
                                    ondrop: move |event| {
                                        event.prevent_default();
                                        event.stop_propagation();
                                        let from_index = dragged_tag_index();
                                        let to_index = drag_target_tag_index();
                                        if let (Some(from_index), Some(to_index)) = (from_index, to_index) {
                                            reorder_items(&mut tag_items.write(), from_index, to_index);
                                        }
                                        dragged_tag_index.set(None);
                                        drag_target_tag_index.set(None);
                                        push_log(&mut event_log, &mut log_counter, "tag list drop");
                                    },
                                    for (original_index, title) in tag_snapshot.iter().enumerate() {
                                        {
                                            let shift_px = row_shift_px(dragged_index, target_index, original_index);
                                            let style = format!(
                                                "display: flex; align-items: center; justify-content: space-between; gap: 12px; border: 1px solid rgba(84, 99, 117, 0.12); border-radius: 12px; background: white; padding: 10px 12px; transform: translateY({shift_px}px); transition: transform 160ms ease, opacity 160ms ease; opacity: {}; pointer-events: {}; cursor: grab;",
                                                if dragged_index == Some(original_index) { "0" } else { "1" },
                                                if dragged_index.is_some() { "none" } else { "auto" }
                                            );
                                            rsx! {
                                                div {
                                                    key: "tag-row-{original_index}",
                                                    style: "position: relative; min-height: 40px;",
                                                    ondragenter: move |_event| {
                                                        if drag_target_tag_index() != Some(original_index) {
                                                            drag_target_tag_index.set(Some(original_index));
                                                            push_log(&mut event_log, &mut log_counter, format!("tag row {original_index} dragenter"));
                                                        }
                                                    },
                                                    ondragover: move |event| {
                                                        event.prevent_default();
                                                        event.stop_propagation();
                                                        if drag_target_tag_index() != Some(original_index) {
                                                            drag_target_tag_index.set(Some(original_index));
                                                        }
                                                    },
                                                    div {
                                                        style: "{style}",
                                                        draggable: "true",
                                                        ondragstart: move |event| {
                                                            event.stop_propagation();
                                                            dragged_tag_index.set(Some(original_index));
                                                            drag_target_tag_index.set(Some(original_index));
                                                            push_log(&mut event_log, &mut log_counter, format!("tag row {original_index} dragstart"));
                                                        },
                                                        ondragend: move |event| {
                                                            event.stop_propagation();
                                                            dragged_tag_index.set(None);
                                                            drag_target_tag_index.set(None);
                                                            push_log(&mut event_log, &mut log_counter, format!("tag row {original_index} dragend"));
                                                        },
                                                        strong { style: "font-size: 14px;", "{title}" }
                                                        span { style: "font-size: 12px; color: #607084;", "drag me" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

            }
        }
    }
}
