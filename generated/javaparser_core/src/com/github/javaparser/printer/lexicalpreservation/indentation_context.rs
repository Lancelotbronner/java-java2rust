use crate::com::github::javaparser::printer::lexicalpreservation::IndentationConstants::STANDARD_INDENTATION_SIZE;
use crate::com::github::javaparser::GeneratedJavaParserConstants;
use java::util::ArrayList;
use java::util::Collections;
use java::util::List;

/// Maintains the current indentation state during lexical preservation operations.
/// This class encapsulates a mutable list of indentation elements (spaces/tabs)
/// that represents the current indentation level. It provides methods to
/// increase/decrease indentation and query the current state.
/// Instances of this class are typically created at the start of a difference
/// application and maintained throughout the process.
pub struct IndentationContext {
	elements: Vec<com::github::javaparser::printer::lexicalpreservation::text_element::TextElement>,
}

impl IndentationContext {
	pub fn new() -> com::github::javaparser::printer::lexicalpreservation::indentation_context::IndentationContext {
		self.elements = ArrayList::new();
	}

	pub fn new(initial_indentation: Vec<com::github::javaparser::printer::lexicalpreservation::text_element::TextElement>) -> com::github::javaparser::printer::lexicalpreservation::indentation_context::IndentationContext {
		self.elements = ArrayList::new(initial_indentation);
	}

	/// Increases indentation by one level.
	/// Adds STANDARD_INDENTATION_SIZE space characters to the current indentation.
	pub fn increase(&self) {
		for i in 0..STANDARD_INDENTATION_SIZE {
			self.elements.add(TokenTextElement::new(GeneratedJavaParserConstants.SPACE, " "));
		}
	}

	/// Decreases indentation by one level.
	/// Removes up to STANDARD_INDENTATION_SIZE characters from the end of the current indentation.
	/// Does nothing if the current indentation has fewer elements than STANDARD_INDENTATION_SIZE.
	pub fn decrease(&self) {
		{
			let mut i: i32 = 0;
			while i < STANDARD_INDENTATION_SIZE && !self.elements.isEmpty() {
				self.elements.remove(self.elements.size() - 1);
				i += 1;
			}
		}
	}

	/// Returns a copy of the current indentation elements.
	/// The returned list is unmodifiable to prevent accidental modifications.
	/// @return unmodifiable view of current indentation elements
	pub fn get_current(&self) -> Vec<com::github::javaparser::printer::lexicalpreservation::text_element::TextElement> {
		return Collections::unmodifiableList(ArrayList::new(self.elements));
	}

	/// Returns the number of indentation characters currently stored.
	/// @return count of indentation elements
	pub fn size(&self) -> i32 {
		return self.elements.size();
	}

	/// Clears all indentation, resetting to zero indentation.
	pub fn clear(&self) {
		self.elements.clear();
	}

	/// Replaces the current indentation with the specified elements.
	/// The provided list is copied to prevent external modifications.
	/// @param newIndentation the new indentation elements (will be copied)
	pub fn set(&self, new_indentation: Vec<com::github::javaparser::printer::lexicalpreservation::text_element::TextElement>) {
		self.elements.clear();
		self.elements.addAll(new_indentation);
	}

	pub fn to_string(&self) -> String {
		return format!("IndentationContext{size={a0 = self.elements.size()}, elements={a1 = self.elements}}");
	}

	pub fn equals(&self, o: ()) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: IndentationContext = o as IndentationContext;
		return self.elements.equals(that.elements);
	}

	pub fn hash_code(&self) -> i32 {
		return self.elements.hashCode();
	}
}