/// A piece of text inside a Javadoc description.
/// <p>
/// For example in <code>A class totally unrelated to {@link String}, I swear!</code> we would have two snippets: one
/// before and one after the inline tag (<code>{@link String}</code>).
pub struct JavadocSnippet {
	text: java::lang::String,
}

impl JavadocSnippet {
	pub fn new(text: &java::lang::String) /* thrown(java.lang.NullPointerException) */ -> crate::com::github::javaparser::javadoc::description::javadoc_snippet::JavadocSnippet {
		let mut self_ = JavadocSnippet {
			text: null,
		};

		if text == null {
			return Err(NullPointerException::new());
		}
		self_.text = text;
		self_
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
		return "JavadocSnippet{" + "text='" + self.text + '\'' + '}';
	}
}

impl crate::com::github::javaparser::javadoc::description::javadoc_description_element::JavadocDescriptionElement for JavadocSnippet {}