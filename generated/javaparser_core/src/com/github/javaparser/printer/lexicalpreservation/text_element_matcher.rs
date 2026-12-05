use crate::com::github::javaparser::printer::lexicalpreservation::*;

pub trait TextElementMatcher {
	fn r#match(&self, text_element: &TextElement) -> bool;

	/// This allows the combination of different TextElementMatcher instances.<br>
	/// If combined, all of the TextElementMatchers have to return true.
	/// @param textElementMatcher TextElementMatcher to combine with this one
	/// @return A new and combined TextElementMatcher of this and textElementMatcher
	fn and(&self, text_element_matcher: &TextElementMatcher) -> TextElementMatcher {
		return |text_element| self.r#match(text_element) && text_element_matcher.r#match(text_element);
	}
}