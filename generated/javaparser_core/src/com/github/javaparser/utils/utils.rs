use java::util::Arrays::asList;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::unary_expr::UnaryExpr;
use java::io::IOException;
use java::io::Reader;
use java::util;
use java::util::function::Function;

/// Any kind of utility.
/// @author Federico Tomassetti
pub struct Utils;

impl Utils {
	pub fn is_null_or_empty<E>(collection: &java::util::Collection) -> bool {
		return collection == null || collection.isEmpty();
	}

	pub fn assert_not_null<T>(o: T) -> T {
		if o == null {
			return Err(AssertionError::new("A reference was unexpectedly null."));
		}
		return o;
	}

	pub fn assert_non_empty(string: &java::lang::String) -> java::lang::String {
		if string == null || string.isEmpty() {
			return Err(AssertionError::new("A string was unexpectedly empty."));
		}
		return string;
	}

	pub fn assert_non_negative<T: java::lang::Number>(number: T) -> T {
		if number.longValue() < 0 {
			return Err(AssertionError::new("A number was unexpectedly negative."));
		}
		return number;
	}

	pub fn assert_positive<T: java::lang::Number>(number: T) -> T {
		if number.longValue() <= 0 {
			return Err(AssertionError::new("A number was unexpectedly non-positive."));
		}
		return number;
	}

	/// @return string with ASCII characters 10 and 13 replaced by the text "\n" and "\r".
	pub fn escape_end_of_lines(string: &java::lang::String) -> java::lang::String {
		let escaped_string: StringBuilder = StringBuilder::new();
		for c in string.toCharArray() {
			match c {
				'\n' => {
					escaped_string.append("\\n");
				},
				'\r' => {
					escaped_string.append("\\r");
				},
				_ => escaped_string.append(c),
			}
		}
		return escaped_string.toString();
	}

	pub fn reader_to_string(reader: &java::io::Reader) -> java::lang::String {
		/* final */ let result: StringBuilder = StringBuilder::new();
		/* final */ let buffer: [Option<char>; 8 * 1024] = [None; 8 * 1024];
		let mut num_chars: i32;
		while (num_chars = reader.read(buffer, 0, buffer.length)) > 0 {
			result.append(buffer, 0, num_chars);
		}
		return result.toString();
	}

	/// @deprecated use screamingToCamelCase
	pub fn to_camel_case(original: &java::lang::String) -> java::lang::String {
		return crate::com::github::javaparser::utils::utils::Utils::screaming_to_camel_case(original);
	}

	/// Transform a string to the camel case conversion.
	/// <p>
	/// For example "ABC_DEF" becomes "abcDef"
	pub fn screaming_to_camel_case(original: &java::lang::String) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		let parts: [String; _] = original.toLowerCase().split("_");
		for i in 0..parts.length {
			sb.append(if i == 0 { parts[i] } else { crate::com::github::javaparser::utils::utils::Utils::capitalize(parts[i]) });
		}
		return sb.toString();
	}

	/// @param input "aCamelCaseString"
	/// @return "A_CAMEL_CASE_STRING"
	pub fn camel_case_to_screaming(input: &java::lang::String) -> java::lang::String {
		if input.isEmpty() {
			return "";
		}
		let scream: StringBuilder = StringBuilder::new(&input.substring(0, 1).toUpperCase());
		for c in input.substring(1).toCharArray() {
			if Character::isUpperCase(c) {
				scream.append("_");
			}
			scream.append(&Character::toUpperCase(c));
		}
		return scream.toString();
	}

	/// Return the next word of the string, in other words it stops when a space is encountered.
	pub fn next_word(string: &java::lang::String) -> java::lang::String {
		let mut index: i32 = 0;
		while index < string.length() && !Character::isWhitespace(&string.charAt(index)) {
			index += 1;
		}
		return string.substring(0, index);
	}

	/// Make an indent by appending indentLevel tab characters to the builder.
	pub fn indent(builder: &java::lang::StringBuilder, indent_level: i32) -> java::lang::StringBuilder {
		for i in 0..indent_level {
			builder.append("\t");
		}
		return builder;
	}

	/// Capitalizes the first character in the string.
	pub fn capitalize(s: &java::lang::String) -> java::lang::String {
		return crate::com::github::javaparser::utils::utils::Utils::string_transformer(s, "capitalize", String::toUpperCase)?;
	}

	/// Lower-cases the first character in the string.
	pub fn decapitalize(s: &java::lang::String) -> java::lang::String {
		return crate::com::github::javaparser::utils::utils::Utils::string_transformer(s, "decapitalize", String::toLowerCase)?;
	}

	fn string_transformer(s: &java::lang::String, operation_description: &java::lang::String, transformation: &java::util::function::Function) -> java::lang::String {
		if s.isEmpty() {
			return Err(IllegalArgumentException::new(&String::format("You cannot %s an empty string", operation_description)));
		}
		return transformation.apply(&s.substring(0, 1)) + s.substring(1);
	}

	/// @return true if the value is null, an empty Optional, or an empty String.
	pub fn value_is_null_or_empty(value: &mut java::lang::Object) -> bool {
		if value == null {
			return true;
		}
		if java::lang::instance_of::<Optional>(value) {
			if (value as Optional).isPresent() {
				value = (value as Optional).get();
			} else {
				return true;
			}
		}
		if java::lang::instance_of::<Collection>(value) {
			if (value as Collection).isEmpty() {
				return true;
			}
		}
		return false;
	}

	pub fn value_is_null_or_empty_string_or_optional(value: &java::lang::Object) -> bool {
		// is null?
		if value == null {
			return true;
		}
		//        return false;
		return if java::lang::instance_of::<Optional>(value) { !(value as Optional).isPresent() } else { false };
	}

	/// Like {@link List#set(int, Object)} at {@link List#indexOf(Object)}, but using ==, not equals.
	pub fn replace_element_by_object_identity<E>(list: &java::util::List, old_object: E, new_object: E) {
		let index: i32 = crate::com::github::javaparser::utils::utils::Utils::index_of_element_by_object_identity(list, old_object);
		if index == -1 {
			return;
		}
		list.set(index, new_object);
	}

	/// Like {@link List#remove(Object)}, but using ==, not equals.
	pub fn remove_element_by_object_identity<E>(list: &java::util::List, o: E) {
		let index: i32 = crate::com::github::javaparser::utils::utils::Utils::index_of_element_by_object_identity(list, o);
		if index == -1 {
			return;
		}
		list.remove(index);
	}

	/// Like {@link List#indexOf(Object)}, but using ==, not equals.
	pub fn index_of_element_by_object_identity<E>(list: &java::util::List, o: E) -> i32 {
		for i in 0..list.size() {
			let list_o: Object = list.get(i);
			if o == list_o {
				return i;
			}
		}
		return -1;
	}

	/// @return a set of the items.
	pub fn set<T>(items: &[T]) -> java::util::Set {
		return HashSet::new(&java::util::Arrays::asList(items));
	}

	/// @return content, with all kinds of EOL characters replaced by desiredEndOfLineCharacter
	pub fn normalize_eol_in_text_block(content: &java::lang::String, desired_end_of_line_character: &java::lang::String) -> java::lang::String {
		return content.replaceAll("\\R", desired_end_of_line_character);
	}

	/// @return content, with all kinds of EOL characters replaced by desiredEndOfLineCharacter
	pub fn normalize_eol_in_text_block(content: &java::lang::String, desired_end_of_line_character: &crate::com::github::javaparser::utils::line_separator::LineSeparator) -> java::lang::String {
		return crate::com::github::javaparser::utils::utils::Utils::normalize_eol_in_text_block(content, &desired_end_of_line_character.as_raw_string());
	}

	/// @return the filename with the last "." and everything following it removed.
	pub fn remove_file_extension(filename: &java::lang::String) -> java::lang::String {
		let extension_index: i32 = filename.lastIndexOf(".");
		if extension_index == -1 {
			return filename;
		}
		return filename.substring(0, extension_index);
	}

	/// Like {@link String#trim()}, but only the trailing spaces.
	pub fn trim_trailing_spaces(line: &mut java::lang::String) -> java::lang::String {
		while line.length() > 0 && line.charAt(line.length() - 1) <= 0x20 {
			line = line.substring(0, line.length() - 1);
		}
		return line;
	}

	/// Checks, if the parent is a unary expression with a minus operator. Used to check for negative literals.
	pub fn has_unary_minus_as_parent(n: &crate::com::github::javaparser::ast::node::Node) -> bool {
		return n.get_parent_node().filter(|parent| java::lang::instance_of::<UnaryExpr>(parent)).map(|parent| parent as UnaryExpr).map(|unary_expr| unary_expr.get_operator() == crate::com::github::javaparser::ast::expr::unary_expr::Operator::Minus).orElse(false);
	}
}