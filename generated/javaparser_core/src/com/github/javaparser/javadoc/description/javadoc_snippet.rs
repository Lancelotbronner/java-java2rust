/// A piece of text inside a Javadoc description.
/// <p>
/// For example in <code>A class totally unrelated to {@link String}, I swear!</code> we would have two snippets: one
/// before and one after the inline tag (<code>{@link String}</code>).
pub struct JavadocSnippet {
	text: java::lang::String,
}

impl JavadocSnippet {
	pub fn new(text: &java::lang::String) /* thrown(java.lang.NullPointerException) */ -> com::github::javaparser::javadoc::description::javadoc_snippet::JavadocSnippet {
		if text == null {
			return Err(NullPointerException::new());
		}
		self.text = text;
	}

	pub fn to_text(&self) -> java::lang::String {
		return self.text;
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: JavadocSnippet = o as JavadocSnippet;
		return self.text.equals(that.text);
	}

	pub fn hash_code(&self) -> i32 {
		return self.text.hashCode();
	}

	pub fn to_string(&self) -> java::lang::String {
		return format!("JavadocSnippet{text='{a0 = self.text}{a1 = '\''}{a2 = '}'}");
	}
}

impl com::github::javaparser::javadoc::description::javadoc_description_element::JavadocDescriptionElement for JavadocSnippet {}