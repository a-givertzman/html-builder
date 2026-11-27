use std::fmt::{Debug, Display, Write};

use sal_sync::{collections::FxHashMap, sync::channel::{self, Receiver, Sender}};
///
/// Alias для удобства и понимания
type Key = String;
///
/// ### Изолированный контекст перевода для генерации отчетов.
/// Хранит плоский словарь (ключ-значение) для конкретного языка,
/// обеспечивая отказоустойчивый перевод терминов.
// #[derive(Debug)]
pub struct Translation {
    items: FxHashMap<Key, String>,
    /// Перезаписываемый буффер для избежания многократных аллокаций
    buff: Option<KeyBuffer>,
}
impl Translation {
    ///
    /// ### Создает новый контекст перевода из готового словаря.
    /// - `translations` - принимает коллекцию пар `ключ-перевод`
    pub fn new(translations: impl IntoIterator<Item = (Key, String)>) -> Self {
        Self {
            items: FxHashMap::from_iter(translations),
            buff: Some(KeyBuffer::new()),
        }
    }
    ///
    /// ### Создает пустой контекст перевода без словаря.
    pub fn empty() -> Self {
        Self {
            items: FxHashMap::default(),
            buff: None,
        }
    }
    ///
    /// ### Возвращает переведенную строку для заданного ключа.
    /// Если перевод в словаре отсутствует, возвращает ключ.
    pub fn tr<'a, T: Display>(&'a self, key: &'a T) -> LazyTranslation<'a, T> {
        LazyTranslation { ctx: self, key }
    }
}
impl Default for Translation {
    fn default() -> Self {
        Self::empty()
    }
}
///
/// ### Обертка которая откладывает перевод
pub struct LazyTranslation<'a, T: Display> {
    ctx: &'a Translation,
    key: &'a T,
}
//
impl<'a, T: Display> Display for LazyTranslation<'a, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Some(buff) = &self.ctx.buff else {
            // Если мапа пустая, пишем ключ напрямую в escaper/formatter без аллокаций
            return Display::fmt(self.key, f);
        };
        // Чтобы не аллоцировать String для поиска в мапе, мы пишем ключ в одну из
        // заранее аллоцированных строк
        let mut key = buff.take();
        write!(&mut key, "{}", self.key).unwrap();
        match self.ctx.items.get(key.as_ref()) {
            Some(translated_str) => f.write_str(translated_str),
            None => f.write_str(key.as_ref()),
        }
    }
}
//
impl Debug for Translation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Translation")
            .field("items", &self.items)
            .finish()
    }
}

///
/// Перезаписываемый буффер для избежания многократных аллокаций
struct KeyBuffer {
    buf: (Sender<String>, Receiver<String>),
}
impl<'a> KeyBuffer {
    pub fn new() -> Self {
        Self {
            buf: channel::unbounded(),
        }
    }
    pub fn take(&'a self) -> KeyTr<'a> {
        let key = match self.buf.1.try_recv() {
            Ok(Some(mut key)) => {
                key.clear();
                key
            }
            _ => String::new(),
        };
        KeyTr { parent: &self.buf.0, key }
    }
}

struct KeyTr<'a> {
    parent: &'a Sender<String>,
    key: String,
}
impl<'a> AsRef<str> for KeyTr<'a> {
    fn as_ref(&self) -> &str {
        &self.key
    }
}
impl<'a> std::fmt::Write for KeyTr<'a> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.key.push_str(s);
        Ok(())
    }
}
impl<'a> Drop for KeyTr<'a> {
    fn drop(&mut self) {
        let key = std::mem::take(&mut self.key);
        let _ = self.parent.send(key);
    }
}