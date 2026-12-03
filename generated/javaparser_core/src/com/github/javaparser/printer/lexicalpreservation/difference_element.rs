use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement;

pub trait DifferenceElement {
	fn added(element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement {
		return Added::new(element);
	}

	fn removed(element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement {
		return Removed::new(element);
	}

	fn kept(element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement {
		return Kept::new(element);
	}

	/// Return the CsmElement considered in this DifferenceElement.
	fn get_element(&self) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement;

	fn is_added(&self) -> bool;

	fn is_removed(&self) -> bool;

	fn is_kept(&self) -> bool;

	fn is_child(&self) -> bool {
		return java::lang::instance_of::<CsmChild>(self.get_element());
	}

	/*
	     * If the {@code DifferenceElement} wraps an EOL token then this method returns a new wrapped {@code CsmElement}
	     * with the specified line separator. The line separator parameter must be a {@code CsmToken} with a valid line
	     * separator. By default this method returns the instance itself.
	     */
	fn replace_eol_tokens(&self, line_separator: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement {
		return self;
	}
}