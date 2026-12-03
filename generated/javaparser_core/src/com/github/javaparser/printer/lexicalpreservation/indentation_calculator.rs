use crate::com::github::javaparser::printer::lexicalpreservation::indentation_constants::IndentationConstants::STANDARD_INDENTATION_SIZE;
use crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants;
use java::util::ArrayList;
use java::util::Collections;
use java::util::List;

/// Provides stateless utility methods for indentation calculations and analysis.
/// This class contains pure functions that compute indentation-related values
/// without maintaining any state. All methods are static and can be used
/// independently without creating an instance.
/// Typical operations include:
/// - Computing indentation from preceding elements
/// - Analyzing indentation context for enforcement
/// - Creating standard indentation blocks
/// - Extracting indentation from token sequences
/// @see IndentationContext for stateful indentation management
pub struct IndentationCalculator;

impl IndentationCalculator {
	fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::printer::lexicalpreservation::indentation_calculator::IndentationCalculator {
		let mut self_ = IndentationCalculator;

		return Err(AssertionError::new("IndentationCalculator is a utility class and should not be instantiated"));
		self_
	}

	/// Computes the indentation that should be used based on the elements preceding
	/// the current position. This analyzes the elements to find the last newline
	/// and extracts all whitespace characters that follow it.
	/// This method is used when we need to match existing indentation in the source code.
	/// @param precedingElements elements before the current position
	/// @return list of indentation elements (spaces/tabs) after the last newline, or empty list if no newline found
	pub fn compute_from_preceding_elements(preceding_elements: &java::util::List) -> java::util::List {
		let eol_index: i32 = crate::com::github::javaparser::printer::lexicalpreservation::indentation_calculator::IndentationCalculator::find_last_newline_index(preceding_elements);
		// No newline found, return empty indentation
		if eol_index < 0 {
			return Collections::emptyList();
		}
		// Extract whitespace elements after the newline
		let result: List = ArrayList::new();
		for i in eol_index + 1..preceding_elements.size() {
			let element: TextElement = preceding_elements.get(i);
			if element.is_space_or_tab() {
				result.add(element);
			} else {
				// Stop at first non-whitespace
				break;
			}
		}
		return result;
	}

	/// Extracts the indentation portion from a list of elements.
	/// This method differs from computeFromPrecedingElements because it doesn't look for
	/// a newline first - it assumes the list represents tokens after a newline and simply
	/// extracts all leading whitespace.
	/// This is useful when we have already collected preceding tokens and want to
	/// extract just the indentation part.
	/// @param precedingTokens tokens that precede the position
	/// @return list of indentation elements (leading whitespace only)
	pub fn extract_indentation_from_tokens(preceding_tokens: &java::util::List) -> java::util::List {
		let indentation: List = ArrayList::new();
		for element in preceding_tokens {
			if element.is_space_or_tab() {
				indentation.add(element);
			} else {
				// Stop at first non-whitespace
				break;
			}
		}
		return indentation;
	}

	/// Creates a single indentation block of STANDARD_INDENTATION_SIZE spaces.
	/// This is used when we need to add one level of indentation temporarily.
	/// @return list containing STANDARD_INDENTATION_SIZE space elements
	pub fn create_indentation_block() -> java::util::List {
		let block: List = ArrayList::new(crate::com::github::javaparser::printer::lexicalpreservation::indentation_constants::IndentationConstants::STANDARD_INDENTATION_SIZE);
		for i in 0..crate::com::github::javaparser::printer::lexicalpreservation::indentation_constants::IndentationConstants::STANDARD_INDENTATION_SIZE {
			block.add(TokenTextElement::new(GeneratedJavaParserConstants.SPACE, " "));
		}
		return block;
	}

	/// Analyzes the indentation enforcement context at a given position in the node text.
	/// <p><b>Context and Purpose:</b></p>
	/// This method is primarily used by the {@link Difference} class during AST modification
	/// to determine if excess whitespace should be removed after deleting elements. When a node
	/// is removed from the AST, surrounding whitespace may need to be adjusted to maintain
	/// proper formatting.
	/// <p><b>Algorithm Overview:</b></p>
	/// The algorithm performs a two-phase scan to identify excess whitespace:
	/// <ol>
	/// <li><b>Backward Scan:</b> Looks backward from the given index to find contiguous
	/// whitespace characters, stopping at either a newline or a non-whitespace element.</li>
	/// <li><b>Forward Scan:</b> If the current position contains whitespace, scans forward
	/// to count additional contiguous whitespace characters.</li>
	/// </ol>
	/// <p><b>Examples:</b></p>
	/// <pre>
	/// Example 1 - Whitespace between elements after deletion:
	/// Before: "public class A { int foo; }"
	/// After deletion of "int foo;": "public class A { [space][space] }"
	/// analyzeEnforcingContext(nodeText, firstSpaceIndex) returns:
	/// - startIndex: index of first space
	/// - extraCharacters: 2 (both spaces should be considered for removal)
	/// Example 2 - Indentation after newline:
	/// Structure: "[newline][space][space][space][space]public"
	/// analyzeEnforcingContext(nodeText, middleSpaceIndex) returns:
	/// - startIndex: index of first space after newline
	/// - extraCharacters: 4 (all indentation spaces)
	/// Example 3 - Non-whitespace interrupts sequence:
	/// Structure: "public[space][space]"
	/// analyzeEnforcingContext(nodeText, firstSpaceIndex) returns:
	/// - startIndex: index of first space (reset due to "public")
	/// - extraCharacters: 2 (spaces after "public")
	/// </pre>
	/// <p><b>Important Behavior:</b></p>
	/// When a non-whitespace element is encountered during the backward scan, the context
	/// is reset (start becomes the current index, extraCharacters becomes 0), but the forward
	/// scan still executes if the current position is whitespace. This allows the method to
	/// identify and count trailing spaces after non-whitespace elements.
	/// @param nodeText the node text being modified
	/// @param index position to analyze (typically points to a position after a deletion)
	/// @return context containing the start index and count of excess whitespace characters
	pub fn analyze_enforcing_context(node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, index: i32) -> crate::com::github::javaparser::printer::lexicalpreservation::indentation_calculator::EnforcingContext {
		// Guard against invalid indices
		if index < 0 || index >= node_text.number_of_elements() {
			return EnforcingContext::new(index, 0);
		}
		// Starting position of whitespace sequence to potentially remove
		let mut start: i32 = index;
		// Total count of excess whitespace characters
		let mut extra_characters: i32 = 0;
		// if there are spaces that should be counted as part of the enforcement context.
		if index < node_text.number_of_elements() && index > 0 {
			{
				let mut i: i32 = index - 1;
				while i >= 0 {
					// Stop at newline - we've found the line boundary
					if node_text.get_text_element(i).is_newline() {
						break;
					}
					// However, we still need to scan forward to count any trailing spaces.
					if !node_text.get_text_element(i).is_space_or_tab() {
						// Reset: we'll only count forward from current position
						start = index;
						extra_characters = 0;
						break;
					}
					// Found whitespace - expand the sequence backward
					// Update start to this earlier position
					start = i;
					// Count this whitespace character
					extra_characters += 1;
					i -= 1;
				}
			}
		}
		//   but we still need to count the 2 trailing spaces.
		if index < node_text.number_of_elements() && node_text.get_text_element(index).is_space_or_tab() {
			for i in index..node_text.number_of_elements() {
				// Stop at newline - end of current line
				if node_text.get_text_element(i).is_newline() {
					break;
				}
				// Stop at non-whitespace - end of whitespace sequence
				if !node_text.get_text_element(i).is_space_or_tab() {
					break;
				}
				// Count this whitespace character
				extra_characters += 1;
			}
		}
		return EnforcingContext::new(start, extra_characters);
	}

	/// Removes excess indentation characters from the node text.
	/// This method modifies the provided NodeText by removing a specified number
	/// of elements starting from the given index.
	/// @param nodeText the node text to modify
	/// @param startIndex where to start removing
	/// @param count how many characters to remove
	/// @return the new index position after removal
	pub fn remove_excess_indentation(node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, start_index: i32, count: i32) -> i32 {
		let mut removed: i32 = 0;
		while start_index >= 0 && start_index < node_text.number_of_elements() && removed < count {
			node_text.remove_element(start_index);
			removed += 1;
		}
		return start_index;
	}

	/// Applies indentation enforcement at the specified position, preserving
	/// the specified number of characters.
	/// This is the main enforcement method that:
	/// 1. Analyzes the context to determine extra whitespace
	/// 2. Calculates how much to remove based on charactersToPreserve
	/// 3. Removes the excess
	/// 4. Returns the adjusted index
	/// @param nodeText the node text to modify
	/// @param index current position
	/// @param charactersToPreserve how many indentation characters to keep
	/// @return the new index position after enforcement
	pub fn enforce_indentation(node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, index: i32, characters_to_preserve: i32) -> i32 {
		let ctx: EnforcingContext = crate::com::github::javaparser::printer::lexicalpreservation::indentation_calculator::IndentationCalculator::analyze_enforcing_context(node_text, index);
		if !ctx.has_extra_characters() {
			return index;
		}
		let to_remove: i32 = if ctx.get_extra_characters() > characters_to_preserve { ctx.get_extra_characters() - characters_to_preserve } else { 0 };
		let new_index: i32 = crate::com::github::javaparser::printer::lexicalpreservation::indentation_calculator::IndentationCalculator::remove_excess_indentation(node_text, &ctx.get_start_index(), to_remove);
		// Adjust for preserved characters
		return if to_remove > 0 { new_index + characters_to_preserve } else { new_index };
	}

	/// Finds the index of the last newline element in the list.
	/// @param elements list to search
	/// @return index of last newline, or -1 if not found
	fn find_last_newline_index(elements: &java::util::List) -> i32 {
		{
			let mut i: i32 = elements.size() - 1;
			while i >= 0 {
				if elements.get(i).is_newline() {
					return i;
				}
				i -= 1;
			}
		}
		return -1;
	}
}

/// Context information for enforcing indentation.
/// Contains the starting position and the number of extra characters to remove.
/// This is an immutable value object returned by analyzeEnforcingContext.
pub struct EnforcingContext {
	start_index: i32,
	extra_characters: i32,
}

impl EnforcingContext {
	pub fn new(start_index: i32, extra_characters: i32) -> crate::com::github::javaparser::printer::lexicalpreservation::indentation_calculator::EnforcingContext {
		let mut self_ = EnforcingContext {
			start_index: 0,
			extra_characters: 0,
		};

		self_.startIndex = start_index;
		self_.extraCharacters = extra_characters;
		self_
	}

	/// Returns the starting index of the whitespace sequence to potentially remove.
	/// @return the start index
	pub fn get_start_index(&self) -> i32 {
		return self.start_index;
	}

	/// Returns the total number of extra whitespace characters found.
	/// @return count of extra characters
	pub fn get_extra_characters(&self) -> i32 {
		return self.extra_characters;
	}

	/// Returns whether there are any extra characters to remove.
	/// @return true if extraCharacters > 0
	pub fn has_extra_characters(&self) -> bool {
		return self.extra_characters > 0;
	}

	pub fn to_string(&self) -> java::lang::String {
		return "EnforcingContext{startIndex=" + self.start_index + ", extraCharacters=" + self.extra_characters + "}";
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: EnforcingContext = o as EnforcingContext;
		return self.start_index == that.startIndex && self.extra_characters == that.extraCharacters;
	}

	pub fn hash_code(&self) -> i32 {
		return 31 * self.start_index + self.extra_characters;
	}
}