use std::{fmt::{Display, Write}, sync::Arc};

use crate::{Translation, documents::{Element, Footer, Header, Section, Tag, write_escaped}};

///
/// Writes formatted data into a buffer.
macro_rules! w {
    ($o:expr, $($t:tt)*) => {
        write!($o, $($t)*).unwrap()
    };
}
///
/// Rendere HTML document
#[derive(Debug, Default)]
pub struct Document {
    locale: Arc<Translation>,
    lang: String,
    title: String,
    styles: String,
    header: String,
    content: String,
    footer: String,
}

impl Document {
    pub fn new() -> Self {
        Self::default()
    }
    ///
    /// Добавляем переводы документу
    pub fn localize(mut self, t: impl Into<Arc<Translation>>) -> Self {
        self.locale = t.into();
        self
    }
    ///
    /// Устанавливает язык документа (атрибут lang), по умолчанию `en`
    /// 
    /// Синтаксис: `en` / `ru` / `fr`
    pub fn lang(mut self, v: impl Display) -> Self {
        self.lang.clear();
        write_escaped(&mut self.lang, v);
        self
    }
    ///
    /// Добавляем титул документу.
    /// 
    /// Повторный вызов перезапишет ранее заданный титул.
    pub fn title(mut self, v: impl Display) -> Self {
        let mut title = String::with_capacity(32);
        write_escaped(&mut title, self.locale.tr(&v));
        self.title = title;
        self
    }
    ///
    /// Добавляет css стили.
    /// 
    /// Повторный вызов склеит стили через разделитель "\n".
    pub fn style(mut self, css: impl Display) -> Self {
        w!(self.styles, "{}", css);
        w!(self.styles, "\n");
        self
    }
    ///
    /// Добавляем Html елемент
    pub fn el<F>(mut self, t: Tag, build: F) -> Self 
    where 
        F: FnOnce(Element) -> Element 
    {
        let el = Element::new(t)
            .localize(self.locale.clone());
        let el: Element = build(el);
        write!(self.content, "{}", el.build()).unwrap();
        self
    }
    ///
    /// Добавляем Header
    pub fn header<F>(mut self, build: F) -> Self 
    where 
        F: FnOnce(Header) -> Header 
    {
        let header = Header::new()
            .localize(self.locale.clone());
        let header: Header = build(header);
        w!(self.header, "<header");
        if !header.get_id().is_empty() {
            w!(self.header, " id=\"{}\"", header.get_id());
        }
        if !header.classes().is_empty() {
            w!(self.header, " class=\"{}\"", header.classes());
        }
        w!(self.header, ">{}</header>", header.build());
        self
    }
    ///
    /// Добавляем секцию
    pub fn section<F>(mut self, build: F) -> Self 
    where 
        F: FnOnce(Section) -> Section 
    {
        let section = Section::new()
            .localize(self.locale.clone());
        let section: Section = build(section);
        w!(self.content, "<section");
        if !section.get_id().is_empty() {
            w!(self.content, " id=\"{}\"", section.get_id());
        }
        if !section.classes().is_empty() {
            w!(self.content, " class=\"{}\"", section.classes());
        }
        w!(self.content, ">{}</section>", section.build());
        self
    }
    ///
    /// Добавляем footer
    pub fn footer<F>(mut self, build: F) -> Self 
    where 
        F: FnOnce(Footer) -> Footer 
    {
        let footer = Footer::new()
            .localize(self.locale.clone());
        let footer: Footer = build(footer);
        w!(self.footer, "<footer");
        if !footer.get_id().is_empty() {
            w!(self.footer, " id=\"{}\"", footer.get_id());
        }
        if !footer.classes().is_empty() {
            w!(self.footer, " class=\"{}\"", footer.classes());
        }
        w!(self.footer, ">{}</footer>", footer.build());
        self
    }
    ///
    /// Возвращает скомпилированный документ
    pub fn build(mut self) -> String {
        if self.styles.contains("</style") {
            self.styles = self.styles.replace("</style", "<\\/style");
            log::warn!("Document.build | We escaped '</style'. If the layout breaks, delete those tags manually and try rendering again.")
        }
        let mut o = String::with_capacity(2048);
        w!(&mut o,"<!DOCTYPE html>");
        w!(&mut o,"<html lang=\"{}\">", if self.lang.is_empty() { "en" } else { &self.lang });
        w!(&mut o,"<head>");
        w!(&mut o,"<meta charset=\"UTF-8\">");
        w!(&mut o,"<meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">");
        w!(&mut o,"<link rel=\"icon\" href=\"favicon.ico\" type=\"image/x-icon\">");
        w!(&mut o,"<title>{}</title>", self.title);
        w!(&mut o,"<style>{}</style>", self.styles);
        w!(&mut o,"</head>");
        w!(&mut o,"<body>");
        w!(&mut o,"{}", self.header);
        w!(&mut o,"<main>{}</main>", self.content);
        w!(&mut o,"{}", self.footer);
        w!(&mut o,"</body>");
        w!(&mut o,"</html>");
        o
    }
}
