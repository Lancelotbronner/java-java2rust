/// Operations on {@link CharSequence} that are
/// {@code null} safe.
/// @see CharSequence
/// @since 3.0
pub struct CharSequenceUtils;

impl CharSequenceUtils {
	const NOT_FOUND: i32 = -1;

	const TO_STRING_LIMIT: i32 = 16;

	fn check_later_than1(cs: &java::lang::CharSequence, search_char: &java::lang::CharSequence, len2: i32, start1: i32) -> bool {
		{
			let mut i: i32 = 1;
			let mut j: i32 = len2 - 1;
			while i <= j {
				if cs.charAt(start1 + i) != search_char.charAt(i) || cs.charAt(start1 + j) != search_char.charAt(j) {
					return false;
				}
				i += 1;
				j -= 1;
			}
		}
		return true;
	}

	/// Used by the indexOf(CharSequence methods) as a green implementation of indexOf.
	/// @param cs         the {@link CharSequence} to be processed
	/// @param searchChar the {@link CharSequence} to be searched for
	/// @param start      the start index
	/// @return the index where the search sequence was found, or {@code -1} if there is no such occurrence.
	fn index_of(cs: &java::lang::CharSequence, search_char: &java::lang::CharSequence, start: i32) -> i32 {
		if cs == null || search_char == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		if java::lang::instance_of::<String>(cs) {
			return (cs as String).indexOf(&search_char.toString(), start);
		}
		if java::lang::instance_of::<StringBuilder>(cs) {
			return (cs as StringBuilder).indexOf(&search_char.toString(), start);
		}
		if java::lang::instance_of::<StringBuffer>(cs) {
			return (cs as StringBuffer).indexOf(&search_char.toString(), start);
		}
		return cs.toString().indexOf(&search_char.toString(), start);
	//        if (cs instanceof String && searchChar instanceof String) {
	//            // TODO: Do we assume searchChar is usually relatively small;
	//            //       If so then calling toString() on it is better than reverting to
	//            //       the green implementation in the else block
	//            return ((String) cs).indexOf((String) searchChar, start);
	//        } else {
	//            // TODO: Implement rather than convert to String
	//            return cs.toString().indexOf(searchChar.toString(), start);
	//        }
	}

	/// Returns the index within {@code cs} of the first occurrence of the specified character, starting the search at the specified index.
	/// <p>
	/// If a character with value {@code searchChar} occurs in the character sequence represented by the {@code cs} object at an index no smaller than
	/// {@code start}, then the index of the first such occurrence is returned. For values of {@code searchChar} in the range from 0 to 0xFFFF (inclusive), this
	/// is the smallest value <em>k</em> such that:
	/// </p>
	/// <pre>
	/// (this.charAt(<em>k</em>) == searchChar) &amp;&amp; (<em>k</em> &gt;= start)
	/// </pre>
	/// <p>
	/// is true. For other values of {@code searchChar}, it is the smallest value <em>k</em> such that:
	/// </p>
	/// <pre>
	/// (this.codePointAt(<em>k</em>) == searchChar) &amp;&amp; (<em>k</em> &gt;= start)
	/// </pre>
	/// <p>
	/// is true. In either case, if no such character occurs inm {@code cs} at or after position {@code start}, then {@code -1} is returned.
	/// </p>
	/// <p>
	/// There is no restriction on the value of {@code start}. If it is negative, it has the same effect as if it were zero: the entire {@link CharSequence} may
	/// be searched. If it is greater than the length of {@code cs}, it has the same effect as if it were equal to the length of {@code cs}: {@code -1} is
	/// returned.
	/// </p>
	/// <p>
	/// All indices are specified in {@code char} values (Unicode code units).
	/// </p>
	/// @param cs         the {@link CharSequence} to be processed, not null
	/// @param searchChar the char to be searched for
	/// @param start      the start index, negative starts at the string start
	/// @return the index where the search char was found, -1 if not found
	/// @since 3.6 updated to behave more like {@link String}
	fn index_of(cs: &java::lang::CharSequence, search_char: i32, mut start: i32) -> i32 {
		if java::lang::instance_of::<String>(cs) {
			return (cs as String).indexOf(search_char, start);
		}
		/* final */ let sz: i32 = cs.length();
		if start < 0 {
			start = 0;
		}
		if search_char < Character::MIN_SUPPLEMENTARY_CODE_POINT {
			for i in start..sz {
				if cs.charAt(i) == search_char {
					return i;
				}
			}
			return crate::org::apache::commons::lang3::char_sequence_utils::CharSequenceUtils::NOT_FOUND;
		}
		//supplementary characters (LANG1300)
		if search_char <= Character::MAX_CODE_POINT {
			/* final */ let chars: [char; _] = Character::toChars(search_char);
			for i in start..sz - 1 {
				/* final */ let high: char = cs.charAt(i);
				/* final */ let low: char = cs.charAt(i + 1);
				if high == chars[0] && low == chars[1] {
					return i;
				}
			}
		}
		return crate::org::apache::commons::lang3::char_sequence_utils::CharSequenceUtils::NOT_FOUND;
	}

	/// Used by the lastIndexOf(CharSequence methods) as a green implementation of lastIndexOf
	/// @param cs the {@link CharSequence} to be processed
	/// @param searchChar the {@link CharSequence} to find
	/// @param start the start index
	/// @return the index where the search sequence was found
	fn last_index_of(cs: &java::lang::CharSequence, search_char: &java::lang::CharSequence, mut start: i32) -> i32 {
		if search_char == null || cs == null {
			return crate::org::apache::commons::lang3::char_sequence_utils::CharSequenceUtils::NOT_FOUND;
		}
		if java::lang::instance_of::<String>(search_char) {
			if java::lang::instance_of::<String>(cs) {
				return (cs as String).lastIndexOf(search_char as String, start);
			}
			if java::lang::instance_of::<StringBuilder>(cs) {
				return (cs as StringBuilder).lastIndexOf(search_char as String, start);
			}
			if java::lang::instance_of::<StringBuffer>(cs) {
				return (cs as StringBuffer).lastIndexOf(search_char as String, start);
			}
		}
		/* final */ let len1: i32 = cs.length();
		/* final */ let len2: i32 = search_char.length();
		if start > len1 {
			start = len1;
		}
		if start < 0 || len2 > len1 {
			return crate::org::apache::commons::lang3::char_sequence_utils::CharSequenceUtils::NOT_FOUND;
		}
		if len2 == 0 {
			return start;
		}
		if len2 <= crate::org::apache::commons::lang3::char_sequence_utils::CharSequenceUtils::TO_STRING_LIMIT {
			if java::lang::instance_of::<String>(cs) {
				return (cs as String).lastIndexOf(&search_char.toString(), start);
			}
			if java::lang::instance_of::<StringBuilder>(cs) {
				return (cs as StringBuilder).lastIndexOf(&search_char.toString(), start);
			}
			if java::lang::instance_of::<StringBuffer>(cs) {
				return (cs as StringBuffer).lastIndexOf(&search_char.toString(), start);
			}
		}
		if start + len2 > len1 {
			start = len1 - len2;
		}
		/* final */ let char0: char = search_char.charAt(0);
		let mut i: i32 = start;
		while true {
			while cs.charAt(i) != char0 {
				i -= 1;
				if i < 0 {
					return crate::org::apache::commons::lang3::char_sequence_utils::CharSequenceUtils::NOT_FOUND;
				}
			}
			if crate::org::apache::commons::lang3::char_sequence_utils::CharSequenceUtils::check_later_than1(cs, search_char, len2, i) {
				return i;
			}
			i -= 1;
			if i < 0 {
				return crate::org::apache::commons::lang3::char_sequence_utils::CharSequenceUtils::NOT_FOUND;
			}
		}
	}

	/// Returns the index within {@code cs} of the last occurrence of the specified character, searching backward starting at the specified index. For values of
	/// {@code searchChar} in the range from 0 to 0xFFFF (inclusive), the index returned is the largest value <em>k</em> such that:
	/// </p>
	/// <pre>
	/// (this.charAt(<em>k</em>) == searchChar) &amp;&amp; (<em>k</em> &lt;= start)
	/// </pre>
	/// <p>
	/// is true. For other values of {@code searchChar}, it is the largest value <em>k</em> such that:
	/// <p>
	/// <pre>
	/// (this.codePointAt(<em>k</em>) == searchChar) &amp;&amp; (<em>k</em> &lt;= start)
	/// </pre>
	/// <p>
	/// is true. In either case, if no such character occurs in {@code cs} at or before position {@code start}, then {@code -1} is returned.
	/// </p>
	/// <p>
	/// All indices are specified in {@code char} values (Unicode code units).
	/// </p>
	/// @param cs         the {@link CharSequence} to be processed.
	/// @param searchChar the char to be searched for.
	/// @param start      the start index, negative returns -1, beyond length starts at end.
	/// @return the index where the search char was found, -1 if not found.
	/// @since 3.6 updated to behave more like {@link String}
	fn last_index_of(cs: &java::lang::CharSequence, search_char: i32, mut start: i32) -> i32 {
		if java::lang::instance_of::<String>(cs) {
			return (cs as String).lastIndexOf(search_char, start);
		}
		/* final */ let sz: i32 = cs.length();
		if start < 0 {
			return crate::org::apache::commons::lang3::char_sequence_utils::CharSequenceUtils::NOT_FOUND;
		}
		if start >= sz {
			start = sz - 1;
		}
		if search_char < Character::MIN_SUPPLEMENTARY_CODE_POINT {
			{
				let mut i: i32 = start;
				while i >= 0 {
					if cs.charAt(i) == search_char {
						return i;
					}
					i -= 1;
				}
			}
			return crate::org::apache::commons::lang3::char_sequence_utils::CharSequenceUtils::NOT_FOUND;
		}
		//NOTE - we must do a forward traversal for this to avoid duplicating code points
		if search_char <= Character::MAX_CODE_POINT {
			/* final */ let chars: [char; _] = Character::toChars(search_char);
			//make sure it's not the last index
			if start == sz - 1 {
				return crate::org::apache::commons::lang3::char_sequence_utils::CharSequenceUtils::NOT_FOUND;
			}
			{
				let mut i: i32 = start;
				while i >= 0 {
					/* final */ let high: char = cs.charAt(i);
					/* final */ let low: char = cs.charAt(i + 1);
					if chars[0] == high && chars[1] == low {
						return i;
					}
					i -= 1;
				}
			}
		}
		return crate::org::apache::commons::lang3::char_sequence_utils::CharSequenceUtils::NOT_FOUND;
	}

	/// Green implementation of regionMatches.
	/// @param cs the {@link CharSequence} to be processed
	/// @param ignoreCase whether or not to be case-insensitive
	/// @param thisStart the index to start on the {@code cs} CharSequence
	/// @param substring the {@link CharSequence} to be looked for
	/// @param start the index to start on the {@code substring} CharSequence
	/// @param length character length of the region
	/// @return whether the region matched
	/// @see String#regionMatches(boolean, int, String, int, int)
	fn region_matches(cs: &java::lang::CharSequence, ignore_case: bool, this_start: i32, substring: &java::lang::CharSequence, start: i32, length: i32) -> bool {
		if java::lang::instance_of::<String>(cs) && java::lang::instance_of::<String>(substring) {
			return (cs as String).regionMatches(ignore_case, this_start, substring as String, start, length);
		}
		let mut index1: i32 = this_start;
		let mut index2: i32 = start;
		let mut tmp_len: i32 = length;
		// Extract these first so we detect NPEs the same as the java.lang.String version
		/* final */ let src_len: i32 = cs.length() - this_start;
		/* final */ let other_len: i32 = substring.length() - start;
		// Check for invalid parameters
		if this_start < 0 || start < 0 || length < 0 {
			return false;
		}
		// Check that the regions are long enough
		if src_len < length || other_len < length {
			return false;
		}
		while { let tmp_len_ = tmp_len; tmp_len -= 1; tmp_len_ } > 0 {
			/* final */ let c1: char = cs.charAt({ let index1_ = index1; index1 += 1; index1_ });
			/* final */ let c2: char = substring.charAt({ let index2_ = index2; index2 += 1; index2_ });
			if c1 == c2 {
				continue;
			}
			if !ignore_case {
				return false;
			}
			// The real same check as in String#regionMatches(boolean, int, String, int, int):
			/* final */ let u1: char = Character::toUpperCase(c1);
			/* final */ let u2: char = Character::toUpperCase(c2);
			if u1 != u2 && Character::toLowerCase(u1) != Character::toLowerCase(u2) {
				return false;
			}
		}
		return true;
	}

	/// Returns a new {@link CharSequence} that is a subsequence of this
	/// sequence starting with the {@code char} value at the specified index.
	/// <p>This provides the {@link CharSequence} equivalent to {@link String#substring(int)}.
	/// The length (in {@code char}) of the returned sequence is {@code length() - start},
	/// so if {@code start == end} then an empty sequence is returned.</p>
	/// @param cs  the specified subsequence, null returns null
	/// @param start  the start index, inclusive, valid
	/// @return a new subsequence, may be null
	/// @throws IndexOutOfBoundsException if {@code start} is negative or if
	/// {@code start} is greater than {@code length()}
	pub fn sub_sequence(cs: &java::lang::CharSequence, start: i32) -> java::lang::CharSequence {
		return if cs == null { null } else { cs.subSequence(start, &cs.length()) };
	}

	/// Converts the given CharSequence to a char[].
	/// @param source the {@link CharSequence} to be processed.
	/// @return the resulting char array, never null.
	/// @since 3.11
	pub fn to_char_array(source: &java::lang::CharSequence) -> &[u16] {
		/* final */ let len: i32 = StringUtils::length(source);
		if len == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_CHAR_ARRAY;
		}
		if java::lang::instance_of::<String>(source) {
			return (source as String).toCharArray();
		}
		/* final */ let array: [Option<char>; len] = [None; len];
		for i in 0..len {
			array[i] = source.charAt(i);
		}
		return array;
	}

	pub fn new() -> crate::org::apache::commons::lang3::char_sequence_utils::CharSequenceUtils {
		let mut self_ = CharSequenceUtils;
	// empty
		self_
	}
}