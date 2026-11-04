pub trait TextElementMatcher {
	fn r#match(&self, text_element: &crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement) -> bool;

	/// This allows the combination of different TextElementMatcher instances.<br>
	/// If combined, all of the TextElementMatchers have to return true.
	/// @param textElementMatcher TextElementMatcher to combine with this one
	/// @return A new and combined TextElementMatcher of this and textElementMatcher
	fn and(&self, text_element_matcher: &crate::com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher) -> crate::com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher {
		return |text_element| self.r#match(text_element) && text_element_matcher.r#match(text_element);
	}
}