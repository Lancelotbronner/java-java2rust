use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::r#type::primitive_type::PrimitiveType;
use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement;
use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_token::CsmToken;

pub struct Removed {
	element: crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement,
}

impl Removed {
	fn new(element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::lexicalpreservation::removed::Removed {
		let mut self_ = Removed {
			element: null,
		};

		self_.element = element;
		self_
	}

	pub fn to_string(&self) -> java::lang::String {
		return "Removed{" + self.element + '}';
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let removed: Removed = o as Removed;
		return self.element.equals(removed.element);
	}

	pub fn hash_code(&self) -> i32 {
		return self.element.hashCode();
	}

	pub fn get_element(&self) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return self.element;
	}

	pub fn get_child(&self) -> crate::com::github::javaparser::ast::node::Node {
		if self.is_child() {
			let csm_child: CsmChild = self.element as CsmChild;
			return csm_child.get_child();
		}
		return Err(IllegalStateException::new("Removed is not a " + java::lang::class_of::<CsmChild>().getSimpleName()));
	}

	pub fn get_token_type(&self) -> i32 {
		if self.is_token() {
			let csm_token: CsmToken = self.element as CsmToken;
			return csm_token.get_token_type();
		}
		return Err(IllegalStateException::new("Removed is not a " + java::lang::class_of::<CsmToken>().getSimpleName()));
	}

	pub fn is_added(&self) -> bool {
		return false;
	}

	pub fn is_removed(&self) -> bool {
		return true;
	}

	pub fn is_kept(&self) -> bool {
		return false;
	}

	pub fn is_token(&self) -> bool {
		return java::lang::instance_of::<CsmToken>(self.element);
	}

	pub fn is_primitive_type(&self) -> bool {
		if self.is_child() {
			let csm_child: CsmChild = self.element as CsmChild;
			return java::lang::instance_of::<PrimitiveType>(csm_child.get_child());
		}
		return false;
	}

	pub fn is_white_space(&self) -> bool {
		if self.is_token() {
			let csm_token: CsmToken = self.element as CsmToken;
			return csm_token.is_white_space();
		}
		return false;
	}

	pub fn is_white_space_not_eol(&self) -> bool {
		if self.is_token() {
			let csm_token: CsmToken = self.element as CsmToken;
			return csm_token.is_white_space_not_eol();
		}
		return false;
	}

	pub fn is_new_line(&self) -> bool {
		if self.is_token() {
			let csm_token: CsmToken = self.element as CsmToken;
			return csm_token.is_new_line();
		}
		return false;
	}
}

impl crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement for Removed {}