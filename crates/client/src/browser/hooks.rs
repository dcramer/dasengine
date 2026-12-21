//! Gives values from the game to the page. See [`Page`](crate::Page).

use super::{Fallible, failed};
use crate::words::Words;
use std::{cell::RefCell, collections::HashMap};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, HtmlElement, HtmlTemplateElement, Node, console};

enum How {
    Text,
    Show(Option<String>),
    Mark,
    Style(String),
    List(Element),
}

/// Which parts of the page show which value.
#[derive(Default)]
pub struct Hooks {
    all: HashMap<String, Vec<(HtmlElement, How)>>,
    /// The texts that stand in the page itself, in English.
    texts: Vec<(Node, String)>,
    /// The language that is spoken. `None` is English.
    words: RefCell<Option<Words>>,
    /// What everything was set to last, to say it again in another language.
    last: RefCell<HashMap<String, String>>,
}

/// Every text below a node, but not what games fill in and not what has `translate="no"`.
fn texts_below(node: &Node, texts: &mut Vec<(Node, String)>) {
    if node.node_type() == Node::TEXT_NODE {
        let text = node.text_content().unwrap_or_default();
        if text.chars().any(char::is_alphabetic) {
            texts.push((node.clone(), text));
        }
        return;
    }
    if let Some(element) = node.dyn_ref::<Element>() {
        let own = element.get_attribute("translate").as_deref() == Some("no");
        if own || matches!(element.tag_name().as_str(), "SCRIPT" | "STYLE" | "TEMPLATE") {
            return;
        }
    }
    let list = node.child_nodes();
    for child in (0..list.length()).filter_map(|i| list.get(i)) {
        texts_below(&child, texts);
    }
}

fn say(words: Option<&Words>, text: &str) -> String {
    let said = words.and_then(|words| words.say(text));
    said.unwrap_or_else(|| text.to_owned())
}

/// Says a text of the page, and leaves the spaces around it.
fn say_node(words: Option<&Words>, node: &Node, text: &str) {
    let inner = text.trim();
    let said = say(words, inner);
    node.set_text_content(Some(&text.replacen(inner, &said, 1)));
}

fn every(within: &Element, attribute: &str) -> Vec<(HtmlElement, String)> {
    let mut found = Vec::new();
    if let Some(value) = within.get_attribute(attribute) {
        found.push((within.clone().unchecked_into(), value));
    }
    if let Ok(list) = within.query_selector_all(&format!("[{attribute}]")) {
        for i in 0..list.length() {
            if let Some(element) = list.get(i).map(|node| node.unchecked_into::<HtmlElement>()) {
                let value = element.get_attribute(attribute).unwrap_or_default();
                found.push((element, value));
            }
        }
    }
    found
}

/// Only touches the page if something is different, because every touch costs the browser work.
fn set_text(words: Option<&Words>, element: &HtmlElement, value: &str) {
    let named = || element.closest("[translate=no]").is_ok_and(|found| found.is_some());
    let said = words.filter(|_| !named()).and_then(|words| words.say(value));
    let value = said.as_deref().unwrap_or(value);
    if element.text_content().as_deref() != Some(value) {
        element.set_text_content(Some(value));
    }
}

/// A film shows the picture, and nothing that a page lays over it. Also what a game adds to its page later.
fn only_the_picture(filmed: bool) {
    const NAME: &str = "das-filmed";
    let Some(document) = web_sys::window().and_then(|window| window.document()) else { return };
    match (document.get_element_by_id(NAME), document.document_element()) {
        (Some(style), _) if !filmed => style.remove(),
        (None, Some(root)) if filmed => {
            let Ok(style) = document.create_element("style") else { return };
            style.set_id(NAME);
            style.set_text_content(Some(
                "* { visibility: hidden !important; cursor: none !important } canvas { visibility: visible !important }",
            ));
            let _ = root.append_child(&style);
        }
        _ => {}
    }
}

fn set_mark(element: &HtmlElement, value: &str) {
    if element.get_attribute("data-is").as_deref() != Some(value) {
        let _ = element.set_attribute("data-is", value);
    }
}

impl Hooks {
    pub fn find(document: &Document) -> Fallible<Self> {
        let mut hooks = Self::default();
        let root: Element = document.document_element().ok_or("the page is empty")?;
        let mut add = |element, name: &str, how| {
            hooks.all.entry(name.to_owned()).or_default().push((element, how));
        };
        for (element, name) in every(&root, "data-text") {
            add(element, &name, How::Text);
        }
        for (element, rule) in every(&root, "data-show") {
            // Nothing has a value yet. `name=` is for what is there until it has one.
            element.set_hidden(!rule.ends_with('='));
            match rule.split_once('=') {
                Some((name, value)) => add(element, name, How::Show(Some(value.to_owned()))),
                None => add(element, &rule, How::Show(None)),
            }
        }
        for (element, name) in every(&root, "data-mark") {
            add(element, &name, How::Mark);
        }
        for (element, rules) in every(&root, "data-style") {
            for rule in rules.split(';') {
                let (property, name) = rule.split_once(':').ok_or_else(|| {
                    failed(format!("data-style=\"{rules}\" should be like --health:health"))
                })?;
                add(element.clone(), name.trim(), How::Style(property.trim().to_owned()));
            }
        }
        for (element, name) in every(&root, "data-list") {
            let template = element.query_selector("template")?.ok_or_else(|| {
                failed(format!("the element with data-list=\"{name}\" needs a <template> inside it"))
            })?;
            let row = template.unchecked_into::<HtmlTemplateElement>().content().first_element_child();
            let row = row.ok_or_else(|| failed(format!("the <template> of \"{name}\" is empty")))?;
            element.set_text_content(None);
            add(element, &name, How::List(row));
        }
        if let Some(body) = document.body() {
            texts_below(&body, &mut hooks.texts);
        }
        Ok(hooks)
    }

    /// Says everything in another language, or in English with `None`.
    pub fn speak(&self, words: Option<Words>) {
        for (node, text) in &self.texts {
            say_node(words.as_ref(), node, text);
        }
        self.words.replace(words);
        // Rows have texts of their own, so they are made again.
        for (element, how) in self.all.values().flatten() {
            if matches!(how, How::List(_)) {
                element.set_text_content(None);
            }
        }
        for (name, value) in &*self.last.borrow() {
            self.give(name, value);
        }
    }

    /// A text in the language that is spoken.
    pub fn said(&self, text: &str) -> String {
        say(self.words.borrow().as_ref(), text)
    }

    pub fn set(&self, name: &str, value: &str) {
        self.last.borrow_mut().insert(name.to_owned(), value.to_owned());
        if name == "filmed" {
            only_the_picture(!value.is_empty());
        }
        self.give(name, value);
    }

    fn give(&self, name: &str, value: &str) {
        let words = self.words.borrow();
        let words = words.as_ref();
        for (element, how) in self.all.get(name).into_iter().flatten() {
            match how {
                How::Text => set_text(words, element, value),
                How::Mark => set_mark(element, value),
                How::Show(None) => element.set_hidden(value.is_empty() || value == "0"),
                How::Show(Some(wanted)) => element.set_hidden(value != wanted),
                How::Style(property) => _ = element.style().set_property(property, value),
                How::List(row) => {
                    if let Err(problem) = fill(words, element, row, value) {
                        console::error_2(&failed(format!("the list \"{name}\"")), &problem);
                    }
                }
            }
        }
    }
}

fn fill(words: Option<&Words>, list: &HtmlElement, template: &Element, value: &str) -> Result<(), JsValue> {
    let rows: Vec<&str> = if value.is_empty() { Vec::new() } else { value.split('\n').collect() };
    while list.child_element_count() as usize > rows.len() {
        list.last_element_child().ok_or("a row is gone")?.remove();
    }
    while (list.child_element_count() as usize) < rows.len() {
        let row = template.clone_node_with_deep(true)?;
        let mut texts = Vec::new();
        texts_below(&row, &mut texts);
        for (node, text) in &texts {
            say_node(words, node, text);
        }
        list.append_child(&row)?;
    }
    let mut child = list.first_element_child();
    for row in rows {
        let Some(element) = child else { break };
        let fields: Vec<&str> = row.split('\t').collect();
        let field =
            |index: &str| index.trim().parse().ok().and_then(|i: usize| fields.get(i)).copied().unwrap_or("");
        for (part, index) in every(&element, "data-field") {
            set_text(words, &part, field(&index));
        }
        for (part, index) in every(&element, "data-field-mark") {
            set_mark(&part, field(&index));
        }
        for (part, index) in every(&element, "data-field-do") {
            let _ = part.set_attribute("data-do", field(&index));
        }
        for (part, rules) in every(&element, "data-field-style") {
            for (property, index) in rules.split(';').filter_map(|rule| rule.split_once(':')) {
                part.style().set_property(property.trim(), field(index))?;
            }
        }
        child = element.next_element_sibling();
    }
    Ok(())
}
