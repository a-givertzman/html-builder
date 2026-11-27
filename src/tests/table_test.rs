use debugging::session::{DebugSession, LogLevel};
use sal_core::dbg::Dbg;

use crate::{Translation, colspan, documents::{Document, br, button, div, form, h2, h4, label, strong, table, tbody, td, textarea, th, thead, tr}, tests::chart};
///
/// Testing all basic functioms of the table builder
#[test]
fn basic() {
    DebugSession::new().filter(LogLevel::Debug).init().unwrap();
    let css = std::fs::read_to_string("style.css").unwrap();
    let dbg = Dbg::own("basic-test");
    log::debug!("{dbg} | css loaded from 'style.css'");
    let translation = vec![
        ("Monthly Report", "Ежемесячный отчет"),
        ("📊 Monthly Performance Report", "📊 Ежемесячный отчет о результатах"),
        ("Generated automatically by internal system", "Сгенерировано автоматически внутренней системой"),
        ("Overview", "Обзор"),
        ("This report summarizes key metrics and system performance.", "В данном отчете обобщаются ключевые метрики и показатели производительности системы."),
        ("All values are aggregated and validated.", "Все значения агрегированы и валидированы."),
        ("Data may be delayed up to 5 minutes.", "Данные могут запаздывать до 5 минут."),
        ("Note: ", "Примечание: ")
    ].into_iter().map(|(key, val)| (key.to_string(), val.to_string()));
    let translation = Translation::new(translation);
    let html = Document::new()
        .localize(translation)
        .title("Monthly Report")
        .style(css)
        .header(|header| header
            .class("main-header")
            .h1(|el| el
                .class("main-title")
                .text("📊 Monthly Performance Report")
            )
            .text(|el| el
                .class("subtitle")
                .text("Generated automatically by internal system")
            )
        )
        // --- SECTION 1 ---
        .section(|section| section
        )
        // --- SECTION 2 ---
        .section(|section| section
        )
        // --- SECTION 3 ---
        .section(|section| section
        )
        // --- SECTION 4 ---
        .section(|section| section
        )
        // --- SECTION 5 ---
        .section(|section| section
        )
        // --- SECTION 6 (формы + void) ---
        .section(|section| section
        )
        .footer(|footer| footer
            .class("main-footer")
            .text(|el| el
                .class("footer-text")
                .text("© 2026 Internal System • All rights reserved")
            )
        )
        .build();
    std::fs::File::create("index.html").unwrap();
    std::fs::write("index.html", html).unwrap();
    log::debug!("{dbg} | Result html stored into 'index.html'");
    log::debug!("{dbg} | All done");
}