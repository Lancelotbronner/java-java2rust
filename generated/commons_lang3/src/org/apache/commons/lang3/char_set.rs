use java::io::Serializable;
use java::util::Collections;
use java::util::HashMap;
use java::util::HashSet;
use java::util::Map;
use java::util::Set;
use java::util::stream::Stream;

/// A set of characters.
/// <p>Instances are immutable, but instances of subclasses may not be.</p>
/// <p>#ThreadSafe#</p>
/// @since 1.0
pub struct CharSet {
	set: java::util::Set = Collections::synchronizedSet(HashSet::new()),
}

impl CharSet {
	const serialVersionUID: i64 = 5947847346149275958;

	// init {  // Rust has no static initializer
	// 	crate::org::apache::commons::lang3::char_set::COMMON.put(null, crate::org::apache::commons::lang3::char_set::EMPTY);
	// 	crate::org::apache::commons::lang3::char_set::COMMON.put(crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, crate::org::apache::commons::lang3::char_set::EMPTY);
	// 	crate::org::apache::commons::lang3::char_set::COMMON.put("a-zA-Z", crate::org::apache::commons::lang3::char_set::ASCII_ALPHA);
	// 	crate::org::apache::commons::lang3::char_set::COMMON.put("A-Za-z", crate::org::apache::commons::lang3::char_set::ASCII_ALPHA);
	// 	crate::org::apache::commons::lang3::char_set::COMMON.put("a-z", crate::org::apache::commons::lang3::char_set::ASCII_ALPHA_LOWER);
	// 	crate::org::apache::commons::lang3::char_set::COMMON.put("A-Z", crate::org::apache::commons::lang3::char_set::ASCII_ALPHA_UPPER);
	// 	crate::org::apache::commons::lang3::char_set::COMMON.put("0-9", crate::org::apache::commons::lang3::char_set::ASCII_NUMERIC);
	// }

	/// Factory method to create a new CharSet using a special syntax.
	/// <ul>
	/// <li>{@code null} or empty string ("")
	/// - set containing no characters</li>
	/// <li>Single character, such as "a"
	/// - set containing just that character</li>
	/// <li>Multi character, such as "a-e"
	/// - set containing characters from one character to the other</li>
	/// <li>Negated, such as "^a" or "^a-e"
	/// - set containing all characters except those defined</li>
	/// <li>Combinations, such as "abe-g"
	/// - set containing all the characters from the individual sets</li>
	/// </ul>
	/// <p>The matching order is:</p>
	/// <ol>
	/// <li>Negated multi character range, such as "^a-e"
	/// <li>Ordinary multi character range, such as "a-e"
	/// <li>Negated single character, such as "^a"
	/// <li>Ordinary single character, such as "a"
	/// </ol>
	/// <p>Matching works left to right. Once a match is found the
	/// search starts again from the next character.</p>
	/// <p>If the same range is defined twice using the same syntax, only
	/// one range will be kept.
	/// Thus, "a-ca-c" creates only one range of "a-c".</p>
	/// <p>If the start and end of a range are in the wrong order,
	/// they are reversed. Thus "a-e" is the same as "e-a".
	/// As a result, "a-ee-a" would create only one range,
	/// as the "a-e" and "e-a" are the same.</p>
	/// <p>The set of characters represented is the union of the specified ranges.</p>
	/// <p>There are two ways to add a literal negation character ({@code ^}):</p>
	/// <ul>
	/// <li>As the last character in a string, e.g. {@code CharSet.getInstance("a-z^")}</li>
	/// <li>As a separate element, e.g. {@code CharSet.getInstance("^", "a-z")}</li>
	/// </ul>
	/// <p>Examples using the negation character:</p>
	/// <pre>
	/// CharSet.getInstance("^a-c").contains('a') = false
	/// CharSet.getInstance("^a-c").contains('d') = true
	/// CharSet.getInstance("^^a-c").contains('a') = true // (only '^' is negated)
	/// CharSet.getInstance("^^a-c").contains('^') = false
	/// CharSet.getInstance("^a-cd-f").contains('d') = true
	/// CharSet.getInstance("a-c^").contains('^') = true
	/// CharSet.getInstance("^", "a-c").contains('^') = true
	/// </pre>
	/// <p>All CharSet objects returned by this method will be immutable.</p>
	/// @param setStrs  Strings to merge into the set, may be null
	/// @return a CharSet instance
	/// @since 2.4
	pub fn get_instance(set_strs: &[java::lang::String]) -> crate::org::apache::commons::lang3::char_set::CharSet {
		if set_strs == null {
			unimplemented!();
		}
		if set_strs.length == 1 {
			/* final */ let common: CharSet = crate::org::apache::commons::lang3::char_set::COMMON.get(set_strs[0]);
			if common != null {
				return common;
			}
		}
		return CharSet::new(set_strs);
	}

	fn new(set: &[java::lang::String]) -> crate::org::apache::commons::lang3::char_set::CharSet {
		let mut self_ = CharSet {
			..
		};

		Stream::of(set).forEach(self_::add);
		self_
	}

	/// Add a set definition string to the {@link CharSet}.
	/// @param str  set definition string
	fn add(&self, str: &java::lang::String) {
		if str == null {
			return;
		}
		/* final */ let len: i32 = str.length();
		let mut pos: i32 = 0;
		while pos < len {
			/* final */ let remainder: i32 = len - pos;
			if remainder >= 4 && str.charAt(pos) == '^' && str.charAt(pos + 2) == '-' {
				// negated range
				self.set.add(&CharRange::is_not_in(&str.charAt(pos + 1), &str.charAt(pos + 3)));
				pos += 4;
			} else if remainder >= 3 && str.charAt(pos + 1) == '-' {
				// range
				self.set.add(&CharRange::is_in(&str.charAt(pos), &str.charAt(pos + 2)));
				pos += 3;
			} else if remainder >= 2 && str.charAt(pos) == '^' {
				// negated char
				self.set.add(&CharRange::is_not(&str.charAt(pos + 1)));
				pos += 2;
			} else {
				// char
				self.set.add(&CharRange::is(&str.charAt(pos)));
				pos += 1;
			}
		}
	}

	/// Does the {@link CharSet} contain the specified
	/// character {@code ch}.
	/// @param ch  the character to check for
	/// @return {@code true} if the set contains the characters
	pub fn contains(&self, ch: u16) -> bool {
		synchronized (self.set) {
			return self.set.stream().anyMatch(|range| range.contains(ch));
		}
	}

	// Basics
	/// Compares two {@link CharSet} objects, returning true if they represent
	/// exactly the same set of characters defined in the same way.
	/// <p>The two sets {@code abc} and {@code a-c} are <em>not</em>
	/// equal according to this method.</p>
	/// @param obj  the object to compare to
	/// @return true if equal
	/// @since 2.0
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if obj == self {
			return true;
		}
		if !(java::lang::instance_of::<CharSet>(obj)) {
			return false;
		}
		/* final */ let other: CharSet = obj as CharSet;
		return self.set.equals(other.set);
	}

	/// Gets the internal set as an array of CharRange objects.
	/// @return an array of immutable CharRange objects
	/// @since 2.0
	// NOTE: This is no longer public as CharRange is no longer a public class.
	//       It may be replaced when CharSet moves to Range.
	/*public*/
	fn get_char_ranges(&self) -> &[crate::org::apache::commons::lang3::char_range::CharRange] {
		return self.set.toArray(crate::org::apache::commons::lang3::char_range::EMPTY_ARRAY);
	}

	/// Gets a hash code compatible with the equals method.
	/// @return a suitable hash code
	/// @since 2.0
	pub fn hash_code(&self) -> i32 {
		return 89 + self.set.hashCode();
	}

	/// Gets a string representation of the set.
	/// @return string representation of the set
	pub fn to_string(&self) -> java::lang::String {
		return self.set.toString();
	}
}

impl java::io::Serializable for CharSet {}

pub static EMPTY: crate::org::apache::commons::lang3::char_set::CharSet = CharSet::new(null as String);

pub static ASCII_ALPHA: crate::org::apache::commons::lang3::char_set::CharSet = CharSet::new("a-zA-Z");

pub static ASCII_ALPHA_LOWER: crate::org::apache::commons::lang3::char_set::CharSet = CharSet::new("a-z");

pub static ASCII_ALPHA_UPPER: crate::org::apache::commons::lang3::char_set::CharSet = CharSet::new("A-Z");

pub static ASCII_NUMERIC: crate::org::apache::commons::lang3::char_set::CharSet = CharSet::new("0-9");

static COMMON: java::util::Map = Collections::synchronizedMap(HashMap::new());