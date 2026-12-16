//! Gives values from the game to the page. See [`Page`](crate::Page).

use super::{Fallible, failed};
use std::collections::HashMap;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, HtmlElement, HtmlTemplateElement, console};

enum How {
    Text,
    Show(Option<String>),
    Mark,
    Style(String),
    List(Element),
}

/// Which parts of the page show which value.
#[derive(Default)]
pub struct Hooks(HashMap<String, Vec<(HtmlElement, How)>>);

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
fn set_text(element: &HtmlElement, value: &str) {
    if element.text_content().as_deref() != Some(value) {
        element.set_text_content(Some(value));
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
            hooks.0.entry(name.to_owned()).or_default().push((element, how));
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
        Ok(hooks)
    }

    pub fn set(&self, name: &str, value: &str) {
        for (element, how) in self.0.get(name).into_iter().flatten() {
            match how {
                How::Text => set_text(element, value),
                How::Mark => set_mark(element, value),
                How::Show(None) => element.set_hidden(value.is_empty() || value == "0"),
                How::Show(Some(wanted)) => element.set_hidden(value != wanted),
                How::Style(property) => _ = element.style().set_property(property, value),
                How::List(row) => {
                    if let Err(problem) = fill(element, row, value) {
                        console::error_2(&failed(format!("the list \"{name}\"")), &problem);
                    }
                }
            }
        }
    }
}

fn fill(list: &HtmlElement, template: &Element, value: &str) -> Result<(), JsValue> {
    let rows: Vec<&str> = if value.is_empty() { Vec::new() } else { value.split('\n').collect() };
    while list.child_element_count() as usize > rows.len() {
        list.last_element_child().ok_or("a row is gone")?.remove();
    }
    while (list.child_element_count() as usize) < rows.len() {
        list.append_child(&template.clone_node_with_deep(true)?)?;
    }
    let mut child = list.first_element_child();
    for row in rows {
        let Some(element) = child else { break };
        let fields: Vec<&str> = row.split('\t').collect();
        let field =
            |index: &str| index.trim().parse().ok().and_then(|i: usize| fields.get(i)).copied().unwrap_or("");
        for (part, index) in every(&element, "data-field") {
            set_text(&part, field(&index));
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
