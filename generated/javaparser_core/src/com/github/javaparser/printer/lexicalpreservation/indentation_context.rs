use crate::com::github::javaparser::printer::lexicalpreservation::indentation_constants::IndentationConstants::STANDARD_INDENTATION_SIZE;
use crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants;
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
	elements: java::util::List,
}

impl IndentationContext {
	pub fn new() -> crate::com::github::javaparser::printer::lexicalpreservation::indentation_context::IndentationContext {
		let mut self_ = IndentationContext {
			elements: null,
		};

		self_.elements = ArrayList::new();
		self_
	}

	pub fn new(initial_indentation: &java::util::List) -> crate::com::github::javaparser::printer::lexicalpreservation::indentation_context::IndentationContext {
		let mut self_ = IndentationContext {
			elements: null,
		};

		self_.elements = ArrayList::new(initial_indentation);
		self_
	}

	/// Increases indentation by one level.
	/// Adds STANDARD_INDENTATION_SIZE space characters to the current indentation.
	pub fn increase(&self) {
		for i in 0..crate::com::github::javaparser::printer::lexicalpreservation::indentation_constants::IndentationConstants::STANDARD_INDENTATION_SIZE {
			self.elements.add(TokenTextElement::new(GeneratedJavaParserConstants.SPACE, " "));
		}
	}

	/// Decreases indentation by one level.
	/// Removes up to STANDARD_INDENTATION_SIZE characters from the end of the current indentation.
	/// Does nothing if the current indentation has fewer elements than STANDARD_INDENTATION_SIZE.
	pub fn decrease(&self) {
		{
			let mut i: i32 = 0;
			while i < crate::com::github::javaparser::printer::lexicalpreservation::indentation_constants::IndentationConstants::STANDARD_INDENTATION_SIZE && !self.elements.isEmpty() {
				self.elements.remove(self.elements.size() - 1);
				i += 1;
			}
		}
	}

	/// Returns a copy of the current indentation elements.
	/// The returned list is unmodifiable to prevent accidental modifications.
	/// @return unmodifiable view of current indentation elements
	pub fn get_current(&self) -> java::util::List {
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
	pub fn set(&self, new_indentation: &java::util::List) {
		self.elements.clear();
		self.elements.addAll(new_indentation);
	}

	pub fn to_string(&self) -> java::lang::String {
		return "IndentationContext{size=" + self.elements.size() + ", elements=" + self.elements + "}";
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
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