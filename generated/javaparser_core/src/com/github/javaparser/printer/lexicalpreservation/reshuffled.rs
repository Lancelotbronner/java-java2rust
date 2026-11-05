use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement;
use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_mix::CsmMix;
use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_token::CsmToken;
use java::util::List;
use java::util::stream::Collectors;

/// Elements in a CsmMix have been reshuffled. It could also mean that
/// some new elements have been added or removed to the mix.
pub struct Reshuffled {
	previous_order: crate::com::github::javaparser::printer::concretesyntaxmodel::csm_mix::CsmMix,
	next_order: crate::com::github::javaparser::printer::concretesyntaxmodel::csm_mix::CsmMix,
}

impl Reshuffled {
	fn new(previous_order: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_mix::CsmMix, next_order: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_mix::CsmMix) -> crate::com::github::javaparser::printer::lexicalpreservation::reshuffled::Reshuffled {
		let mut self_ = Reshuffled {
			previous_order: null,
			next_order: null,
		};

		self_.previousOrder = previous_order;
		self_.nextOrder = next_order;
		self_
	}

	pub fn to_string(&self) -> java::lang::String {
		return "Reshuffled{" + self.next_order + ", previous=" + self.previous_order + '}';
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: Reshuffled = o as Reshuffled;
		if !self.previous_order.equals(that.previousOrder) {
			return false;
		}
		return self.next_order.equals(that.nextOrder);
	}

	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = self.previous_order.hash_code();
		result = 31 * result + self.next_order.hash_code();
		return result;
	}

	pub fn get_element(&self) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_mix::CsmMix {
		return self.next_order;
	}

	pub fn get_previous_order(&self) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_mix::CsmMix {
		return self.previous_order;
	}

	pub fn get_next_order(&self) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_mix::CsmMix {
		return self.next_order;
	}

	pub fn is_added(&self) -> bool {
		return false;
	}

	pub fn is_removed(&self) -> bool {
		return false;
	}

	pub fn is_kept(&self) -> bool {
		return false;
	}

	/*
	     * If the {@code DifferenceElement} wraps an EOL token then this method returns a new {@code DifferenceElement}
	     * with all eof token replaced by the specified line separator. The line separator parameter must be a CsmToken with a valid line separator.
	     */
	pub fn replace_eol_tokens(&self, line_separator: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement {
		let modified_next_order: CsmMix = CsmMix::new(&self.replace_tokens(&self.next_order.get_elements(), line_separator));
		let modified_previous_order: CsmMix = CsmMix::new(&self.replace_tokens(&self.previous_order.get_elements(), line_separator));
		return Reshuffled::new(modified_previous_order, modified_next_order);
	}

	/*
	     * Replaces all eol tokens in the list by the specified line separator token
	     */
	fn replace_tokens(&self, elements: &java::util::List, line_separator: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> java::util::List {
		return elements.stream().map(|element| if self.is_new_line_token(element) { line_separator } else { element }).collect(&Collectors::toList());
	}

	/*
	     * Return true if the wrapped {@code CsmElement} is a new line token
	     */
	fn is_new_line_token(&self, element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> bool {
		return self.is_token(element) && (element as CsmToken).is_new_line();
	}

	fn is_token(&self, element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> bool {
		return java::lang::instance_of::<CsmToken>(element);
	}
}

impl crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement for Reshuffled {}