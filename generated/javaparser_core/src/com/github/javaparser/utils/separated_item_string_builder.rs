use crate::com::github::javaparser::utils::*;
use java::lang::*;

/// Builds a string containing a list of items with a prefix, a postfix, and a separator.
/// <br>Example: (1,2,3) which has prefix "(", separator ",", postfix ")" and the items 1 through 3.
/// <p>Java 8 offers the very nice Collectors.joining(String, String, String) which does the same thing.
pub struct SeparatedItemStringBuilder {
	separator: String,
	postfix: String,
	has_items: bool = false,
	builder: StringBuilder,
}

impl SeparatedItemStringBuilder {
	pub fn new(prefix: &String, separator: &String, postfix: &String) -> SeparatedItemStringBuilder {
		let mut self_ = SeparatedItemStringBuilder {
			separator: null,
			postfix: null,
			builder: null,
			..
		};

		self_.builder = StringBuilder::new(prefix);
		self_.separator = separator;
		self_.postfix = postfix;
		self_
	}

	/// Add one item. Either pass a string, or a format for String.format and corresponding arguments.
	pub fn append(&mut self, format: &CharSequence, args: &[Object]) -> SeparatedItemStringBuilder {
		if self.has_items {
			self.builder.append(self.separator);
		}
		self.builder.append(&String::format(&format.toString(), args));
		self.has_items = true;
		return self;
	}

	pub fn has_items(&self) -> bool {
		return self.has_items;
	}

	/// Convert the builder into its final string representation.
	pub fn to_string(&self) -> String {
		// This order of toStringing avoids debuggers from making a mess.
		return self.builder.toString() + self.postfix;
	}
}