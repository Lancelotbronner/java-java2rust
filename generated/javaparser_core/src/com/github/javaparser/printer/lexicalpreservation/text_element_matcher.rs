pub trait TextElementMatcher {
	fn match_(&self, text_element: &com::github::javaparser::printer::lexicalpreservation::text_element::TextElement) -> bool;

	/// This allows the combination of different TextElementMatcher instances.<br>
	/// If combined, all of the TextElementMatchers have to return true.
	/// @param textElementMatcher TextElementMatcher to combine with this one
	/// @return A new and combined TextElementMatcher of this and textElementMatcher
	fn and(&self, text_element_matcher: &com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher) -> com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher {
		return |text_element| self.match_(text_element) && text_element_matcher.match_(text_element);
	}
}