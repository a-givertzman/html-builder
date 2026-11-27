use crate::{TableBuilder, Translation, };

///
/// Пустая таблица содержит только каркас и пустой tbody.
#[test]
fn empty_table() {
    assert_eq!(
        TableBuilder::new().build(),
        "<table><tbody></tbody></table>"
    );
}

/// id и class выводятся в шапке таблицы; порядок вызова не важен,
/// id всегда идёт перед class.
#[test]
fn id_and_classes() {
    let html = TableBuilder::new()
        .class("metrics-table")
        .id("metrics")
        .class("striped")
        .build();
    assert_eq!(
        html,
        "<table id=\"metrics\" class=\"metrics-table striped\"><tbody></tbody></table>"
    );
}

/// Повторный вызов id перезаписывает предыдущее значение.
#[test]
fn id_is_overwritten() {
    let html = TableBuilder::new()
        .id("first")
        .id("second")
        .build();
    assert_eq!(
        html,
        "<table id=\"second\"><tbody></tbody></table>"
    );
}

/// Пустые id и class не попадают в html.
#[test]
fn empty_id_and_class_are_omitted() {
    let html = TableBuilder::new()
        .id("")
        .class("")
        .build();
    assert_eq!(
        html,
        "<table><tbody></tbody></table>"
    );
}

/// id и class принимают любые Display-типы.
#[test]
fn id_and_class_accept_display() {
    let html = TableBuilder::new()
        .id(42)
        .class(7)
        .build();
    assert_eq!(
        html,
        "<table id=\"42\" class=\"7\"><tbody></tbody></table>"
    );
}

/// id и class экранируются.
#[test]
fn attributes_are_escaped() {
    let html = TableBuilder::new()
        .id("a&b")
        .class("<c>")
        .build();
    assert_eq!(
        html,
        "<table id=\"a&amp;b\" class=\"&lt;c&gt;\"><tbody></tbody></table>"
    );
}

/// header выводится в thead, значения экранируются.
#[test]
fn header_is_rendered() {
    let html = TableBuilder::new()
        .header(["Metric", "Value"])
        .build();
    assert_eq!(
        html,
        "<table><thead><tr><th>Metric</th><th>Value</th></tr></thead><tbody></tbody></table>"
    );
}

/// Пустой header не создаёт thead.
#[test]
fn empty_header_omits_thead() {
    let html = TableBuilder::new()
        .header(Vec::<&str>::new())
        .build();
    assert_eq!(
        html,
        "<table><tbody></tbody></table>"
    );
}

/// Повторный вызов header заменяет предыдущий заголовок, а не дополняет его.
#[test]
fn header_is_replaced() {
    let html = TableBuilder::new()
        .header(["Old"])
        .header(["New", "Header"])
        .build();
    assert_eq!(
        html,
        "<table><thead><tr><th>New</th><th>Header</th></tr></thead><tbody></tbody></table>"
    );
}

/// Значения header переводятся через locale.
#[test]
fn header_is_translated() {
    let translation = Translation::new(vec![
        ("Metric".to_string(), "Метрика".to_string()),
    ]);
    let html = TableBuilder::new()
        .localize(translation)
        .header(["Metric", "Unknown"])
        .build();
    assert_eq!(
        html,
        "<table><thead><tr><th>Метрика</th><th>Unknown</th></tr></thead><tbody></tbody></table>"
    );
}

/// Перевод header экранируется так же, как обычный текст.
#[test]
fn translated_header_is_escaped() {
    let translation = Translation::new(vec![
        ("Key".to_string(), "<b>".to_string()),
    ]);
    let html = TableBuilder::new()
        .localize(translation)
        .header(["Key"])
        .build();
    assert_eq!(
        html,
        "<table><thead><tr><th>&lt;b&gt;</th></tr></thead><tbody></tbody></table>"
    );
}

/// Каждый вызов row добавляет отдельную строку.
#[test]
fn rows_are_rendered() {
    let html = TableBuilder::new()
        .row(["Uptime", "99.98"])
        .row(["Latency", "120"])
        .build();
    assert_eq!(
        html,
        "<table><tbody><tr><td>Uptime</td><td>99.98</td></tr><tr><td>Latency</td><td>120</td></tr></tbody></table>"
    );
}

/// Регрессия: буфер ячейки очищается, значения не накапливаются.
#[test]
fn row_cells_do_not_accumulate() {
    let html = TableBuilder::new()
        .row(["a", "b", "c"])
        .build();
    assert_eq!(
        html,
        "<table><tbody><tr><td>a</td><td>b</td><td>c</td></tr></tbody></table>"
    );
}

/// Значения row не переводятся — это документированное поведение.
#[test]
fn row_values_are_not_translated() {
    let translation = Translation::new(vec![
        ("Metric".to_string(), "Метрика".to_string()),
    ]);
    let html = TableBuilder::new()
        .localize(translation)
        .row(["Metric"])
        .build();
    assert_eq!(
        html,
        "<table><tbody><tr><td>Metric</td></tr></tbody></table>"
    );
}

/// Ячейки header и row экранируются.
#[test]
fn cells_are_escaped() {
    let html = TableBuilder::new()
        .header(["<&>"])
        .row(["<script>", "\"quoted\"", "it's", "a & b"])
        .build();
    assert_eq!(
        html,
        "<table><thead><tr><th>&lt;&amp;&gt;</th></tr></thead><tbody><tr><td>&lt;script&gt;</td><td>&quot;quoted&quot;</td><td>it&#39;s</td><td>a &amp; b</td></tr></tbody></table>"
    );
}

/// Пустой row создаёт пустой tr. Текущее поведение; пустой tr невалиден в HTML.
#[test]
fn empty_row_produces_empty_tr() {
    let html = TableBuilder::new()
        .row(Vec::<&str>::new())
        .row(["x"])
        .build();
    assert_eq!(
        html,
        "<table><tbody><tr></tr><tr><td>x</td></tr></tbody></table>"
    );
}

/// header и row принимают любые Display-типы.
#[test]
fn display_types_are_accepted() {
    let html = TableBuilder::new()
        .header([1, 2])
        .row([3.5, 4.5])
        .build();
    assert_eq!(
        html,
        "<table><thead><tr><th>1</th><th>2</th></tr></thead><tbody><tr><td>3.5</td><td>4.5</td></tr></tbody></table>"
    );
}

/// Полная таблица: id, class, переведённый header и несколько строк.
#[test]
fn full_table() {
    let translation = Translation::new(vec![
        ("Metric".to_string(), "Метрика".to_string()),
    ]);
    let html = TableBuilder::new()
        .localize(translation)
        .id("metrics")
        .class("table")
        .header(["Metric", "Value"])
        .row(["Uptime", "99.98"])
        .row(["Latency", "120"])
        .build();
    assert_eq!(
        html,
        "<table id=\"metrics\" class=\"table\"><thead><tr><th>Метрика</th><th>Value</th></tr></thead><tbody><tr><td>Uptime</td><td>99.98</td></tr><tr><td>Latency</td><td>120</td></tr></tbody></table>"
    );
}
