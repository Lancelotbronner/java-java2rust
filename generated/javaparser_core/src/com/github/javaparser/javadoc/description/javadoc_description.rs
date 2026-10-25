use crate::com::github::javaparser::utils::Pair;
use java::util::LinkedList;
use java::util::List;

/// A javadoc text, potentially containing inline tags.
/// For example <code>This class is totally unrelated to {@link com.github.javaparser.Range}</code>
pub struct JavadocDescription {
	elements: Vec<com::github::javaparser::javadoc::description::javadoc_description_element::JavadocDescriptionElement>,
}

impl JavadocDescription {
	pub fn parse_text(text: String) -> com::github::javaparser::javadoc::description::javadoc_description::JavadocDescription {
		let instance: JavadocDescription = JavadocDescription::new();
		let mut index: i32 = 0;
		let mut next_inline_tag_pos: Pair<i32, i32>;
		while (next_inline_tag_pos = com::github::javaparser::javadoc::description::javadoc_description::JavadocDescription::index_of_next_inline_tag(text, index)) != null {
			if next_inline_tag_pos.a != index {
				instance.add_element(JavadocSnippet::new(&text.substring(index, next_inline_tag_pos.a)));
			}
			instance.add_element(&JavadocInlineTag::from_text(&text.substring(next_inline_tag_pos.a, next_inline_tag_pos.b + 1))?);
			index = next_inline_tag_pos.b + 1;
		}
		if index < text.length() {
			instance.add_element(JavadocSnippet::new(&text.substring(index)));
		}
		return instance;
	}

	fn index_of_next_inline_tag(text: String, start: i32) -> com::github::javaparser::utils::pair::Pair {
		let index: i32 = text.indexOf("{@", start);
		if index == -1 {
			unimplemented!();
		}
		// we are interested only in complete inline tags
		let close_index: i32 = text.indexOf("}", index);
		if close_index == -1 {
			unimplemented!();
		}
		return Pair::new(index, close_index);
	}

	pub fn new() -> com::github::javaparser::javadoc::description::javadoc_description::JavadocDescription {
		self.elements = LinkedList::new();
	}

	pub fn new(elements: Vec<com::github::javaparser::javadoc::description::javadoc_description_element::JavadocDescriptionElement>) -> com::github::javaparser::javadoc::description::javadoc_description::JavadocDescription {
		this();
		self.elements.addAll(elements);
	}

	pub fn add_element(&self, element: &com::github::javaparser::javadoc::description::javadoc_description_element::JavadocDescriptionElement) -> bool {
		return self.elements.add(element);
	}

	pub fn get_elements(&self) -> Vec<com::github::javaparser::javadoc::description::javadoc_description_element::JavadocDescriptionElement> {
		return self.elements;
	}

	pub fn to_text(&self) -> String {
		let sb: StringBuilder = StringBuilder::new();
		self.elements.forEach(|e| sb.append(&e.to_text()));
		return sb.toString();
	}

	pub fn is_empty(&self) -> bool {
		return self.to_text().isEmpty();
	}

	pub fn equals(&self, o: ()) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: JavadocDescription = o as JavadocDescription;
		return self.elements.equals(that.elements);
	}

	pub fn hash_code(&self) -> i32 {
		return self.elements.hashCode();
	}

	pub fn to_string(&self) -> String {
		return format!("JavadocDescription{elements={a0 = self.elements}{a1 = '}'}");
	}
}