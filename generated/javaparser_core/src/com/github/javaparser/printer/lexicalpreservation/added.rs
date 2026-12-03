use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement;
use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_indent::CsmIndent;
use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_token::CsmToken;
use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_unindent::CsmUnindent;

pub struct Added {
	element: crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement,
}

impl Added {
	fn new(element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::lexicalpreservation::added::Added {
		let mut self_ = Added {
			element: null,
		};

		self_.element = element;
		self_
	}

	pub fn to_string(&self) -> java::lang::String {
		return "Added{" + self.element + '}';
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let added: Added = o as Added;
		return self.element.equals(added.element);
	}

	pub fn hash_code(&self) -> i32 {
		return self.element.hashCode();
	}

	pub fn get_element(&self) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return self.element;
	}

	pub fn is_added(&self) -> bool {
		return true;
	}

	pub fn is_removed(&self) -> bool {
		return false;
	}

	pub fn is_kept(&self) -> bool {
		return false;
	}

	pub fn is_indent(&self) -> bool {
		return java::lang::instance_of::<CsmIndent>(self.element);
	}

	pub fn is_unindent(&self) -> bool {
		return java::lang::instance_of::<CsmUnindent>(self.element);
	}

	fn is_token(&self) -> bool {
		return java::lang::instance_of::<CsmToken>(self.element);
	}

	pub fn to_text_element(&self) -> crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement {
		if java::lang::instance_of::<CsmChild>(self.element) {
			return ChildTextElement::new(&(self.element as CsmChild).get_child());
		}
		if java::lang::instance_of::<CsmToken>(self.element) {
			return TokenTextElement::new(&(self.element as CsmToken).get_token_type(), &(self.element as CsmToken).get_content());
		}
		return Err(UnsupportedOperationException::new("Unsupported element type: " + self.element.getClass().getSimpleName()));
	}

	/*
	     * If the {@code DifferenceElement} wraps an EOL token then this method returns a new wrapped {@code CsmElement}
	     * with the specified line separator. The line separator parameter must be a CsmToken with a valid line separator.
	     */
	pub fn replace_eol_tokens(&self, line_separator: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement {
		return if self.is_new_line() { Added::new(line_separator) } else { self };
	}

	/*
	     * Return true if the wrapped {@code CsmElement} is a new line token
	     */
	pub fn is_new_line(&self) -> bool {
		return self.is_token() && (self.element as CsmToken).is_new_line();
	}
}

impl crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement for Added {}