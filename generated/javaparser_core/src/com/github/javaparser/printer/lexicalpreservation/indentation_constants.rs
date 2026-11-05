/// Constants related to indentation management in lexical preservation.
/// This class centralizes all indentation-related constants to avoid duplication
/// and ensure consistency across IndentationContext and IndentationCalculator.
pub struct IndentationConstants;

impl IndentationConstants {
	pub const STANDARD_INDENTATION_SIZE: i32 = 4;

	fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::printer::lexicalpreservation::indentation_constants::IndentationConstants {
		let mut self_ = IndentationConstants;

		return Err(AssertionError::new("IndentationConstants is a constants class and should not be instantiated"));
		self_
	}
}