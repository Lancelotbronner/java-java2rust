use java::util::ArrayList;
use java::util::Arrays;
use java::util::Collections;
use java::util::List;
use java::util::ListIterator;
use java::util::NoSuchElementException;
use java::util::StringTokenizer;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::string_utils::StringUtils;

/// Tokenizes a string based on delimiters (separators)
/// and supporting quoting and ignored character concepts.
/// <p>
/// This class can split a String into many smaller strings. It aims
/// to do a similar job to {@link java.util.StringTokenizer StringTokenizer},
/// however it offers much more control and flexibility including implementing
/// the {@link ListIterator} interface. By default, it is set up
/// like {@link StringTokenizer}.
/// </p>
/// <p>
/// The input String is split into a number of <em>tokens</em>.
/// Each token is separated from the next String by a <em>delimiter</em>.
/// One or more delimiter characters must be specified.
/// </p>
/// <p>
/// Each token may be surrounded by quotes.
/// The <em>quote</em> matcher specifies the quote character(s).
/// A quote may be escaped within a quoted section by duplicating itself.
/// </p>
/// <p>
/// Between each token and the delimiter are potentially characters that need trimming.
/// The <em>trimmer</em> matcher specifies these characters.
/// One usage might be to trim whitespace characters.
/// </p>
/// <p>
/// At any point outside the quotes there might potentially be invalid characters.
/// The <em>ignored</em> matcher specifies these characters to be removed.
/// One usage might be to remove new line characters.
/// </p>
/// <p>
/// Empty tokens may be removed or returned as null.
/// </p>
/// <pre>
/// "a,b,c"         - Three tokens "a","b","c"   (comma delimiter)
/// " a, b , c "    - Three tokens "a","b","c"   (default CSV processing trims whitespace)
/// "a, ", b ,", c" - Three tokens "a, " , " b ", ", c" (quoted text untouched)
/// </pre>
/// <table>
/// <caption>StrTokenizer properties and options</caption>
/// <tr>
/// <th>Property</th><th>Type</th><th>Default</th>
/// </tr>
/// <tr>
/// <td>delim</td><td>CharSetMatcher</td><td>{ \t\n\r\f}</td>
/// </tr>
/// <tr>
/// <td>quote</td><td>NoneMatcher</td><td>{}</td>
/// </tr>
/// <tr>
/// <td>ignore</td><td>NoneMatcher</td><td>{}</td>
/// </tr>
/// <tr>
/// <td>emptyTokenAsNull</td><td>boolean</td><td>false</td>
/// </tr>
/// <tr>
/// <td>ignoreEmptyTokens</td><td>boolean</td><td>true</td>
/// </tr>
/// </table>
/// @since 2.2
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/StringTokenizer.html">
/// StringTokenizer</a>.
pub struct StrTokenizer {
	chars: &[u16],
	tokens: &[java::lang::String],
	token_pos: i32,
	delim_matcher: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher,
	quote_matcher: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher,
	ignored_matcher: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher,
	trimmer_matcher: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher,
	empty_as_null: bool,
	ignore_empty_tokens: bool,
}

impl StrTokenizer {
	// @formatter:on
	// @formatter:on
	/// Gets a clone of {@code CSV_TOKENIZER_PROTOTYPE}.
	/// @return a clone of {@code CSV_TOKENIZER_PROTOTYPE}.
	fn get_c_s_v_clone() -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		return crate::org::apache::commons::lang3::text::str_tokenizer::CSV_TOKENIZER_PROTOTYPE.clone() as StrTokenizer;
	}

	/// Gets a new tokenizer instance which parses Comma Separated Value strings
	/// initializing it with the given input.  The default for CSV processing
	/// will be trim whitespace from both ends (which can be overridden with
	/// the setTrimmer method).
	/// <p>
	/// You must call a "reset" method to set the string which you want to parse.
	/// </p>
	/// @return a new tokenizer instance which parses Comma Separated Value strings.
	pub fn get_c_s_v_instance() -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		return crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer::get_c_s_v_clone();
	}

	/// Gets a new tokenizer instance which parses Comma Separated Value strings
	/// initializing it with the given input.  The default for CSV processing
	/// will be trim whitespace from both ends (which can be overridden with
	/// the setTrimmer method).
	/// @param input  the text to parse.
	/// @return a new tokenizer instance which parses Comma Separated Value strings.
	pub fn get_c_s_v_instance(input: &[u16]) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		/* final */ let tok: StrTokenizer = crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer::get_c_s_v_clone();
		tok.reset(input);
		return tok;
	}

	/// Gets a new tokenizer instance which parses Comma Separated Value strings
	/// initializing it with the given input.  The default for CSV processing
	/// will be trim whitespace from both ends (which can be overridden with
	/// the setTrimmer method).
	/// @param input  the text to parse.
	/// @return a new tokenizer instance which parses Comma Separated Value strings.
	pub fn get_c_s_v_instance(input: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		/* final */ let tok: StrTokenizer = crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer::get_c_s_v_clone();
		tok.reset(input);
		return tok;
	}

	/// Gets a clone of {@code TSV_TOKENIZER_PROTOTYPE}.
	/// @return a clone of {@code TSV_TOKENIZER_PROTOTYPE}.
	fn get_t_s_v_clone() -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		return crate::org::apache::commons::lang3::text::str_tokenizer::TSV_TOKENIZER_PROTOTYPE.clone() as StrTokenizer;
	}

	/// Gets a new tokenizer instance which parses Tab Separated Value strings.
	/// The default for CSV processing will be trim whitespace from both ends
	/// (which can be overridden with the setTrimmer method).
	/// <p>
	/// You must call a "reset" method to set the string which you want to parse.
	/// </p>
	/// @return a new tokenizer instance which parses Tab Separated Value strings.
	pub fn get_t_s_v_instance() -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		return crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer::get_t_s_v_clone();
	}

	/// Gets a new tokenizer instance which parses Tab Separated Value strings.
	/// The default for CSV processing will be trim whitespace from both ends
	/// (which can be overridden with the setTrimmer method).
	/// @param input  the string to parse.
	/// @return a new tokenizer instance which parses Tab Separated Value strings.
	pub fn get_t_s_v_instance(input: &[u16]) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		/* final */ let tok: StrTokenizer = crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer::get_t_s_v_clone();
		tok.reset(input);
		return tok;
	}

	/// Gets a new tokenizer instance which parses Tab Separated Value strings.
	/// The default for CSV processing will be trim whitespace from both ends
	/// (which can be overridden with the setTrimmer method).
	/// @param input  the string to parse.
	/// @return a new tokenizer instance which parses Tab Separated Value strings.
	pub fn get_t_s_v_instance(input: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		/* final */ let tok: StrTokenizer = crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer::get_t_s_v_clone();
		tok.reset(input);
		return tok;
	}

	pub fn new() -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		let mut self_ = StrTokenizer {
			chars: null,
			tokens: null,
			token_pos: 0,
			delim_matcher: null,
			quote_matcher: null,
			ignored_matcher: null,
			trimmer_matcher: null,
			empty_as_null: false,
			ignore_empty_tokens: true,
		};

		self_.chars = null;
		self_
	}

	pub fn new(input: &[u16]) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		let mut self_ = StrTokenizer {
			chars: null,
			tokens: null,
			token_pos: 0,
			delim_matcher: null,
			quote_matcher: null,
			ignored_matcher: null,
			trimmer_matcher: null,
			empty_as_null: false,
			ignore_empty_tokens: true,
		};

		self_.chars = ArrayUtils::clone(input);
		self_
	}

	pub fn new(input: &[u16], delim: u16) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		let mut self_ = StrTokenizer::new(input);

		self_.set_delimiter_char(delim);
		self_
	}

	pub fn new(input: &[u16], delim: u16, quote: u16) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		let mut self_ = StrTokenizer::new(input, delim);

		self_.set_quote_char(quote);
		self_
	}

	pub fn new(input: &[u16], delim: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		let mut self_ = StrTokenizer::new(input);

		self_.set_delimiter_string(delim);
		self_
	}

	pub fn new(input: &[u16], delim: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		let mut self_ = StrTokenizer::new(input);

		self_.set_delimiter_matcher(delim);
		self_
	}

	pub fn new(input: &[u16], delim: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher, quote: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		let mut self_ = StrTokenizer::new(input, delim);

		self_.set_quote_matcher(quote);
		self_
	}

	pub fn new(input: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		let mut self_ = StrTokenizer {
			chars: null,
			tokens: null,
			token_pos: 0,
			delim_matcher: null,
			quote_matcher: null,
			ignored_matcher: null,
			trimmer_matcher: null,
			empty_as_null: false,
			ignore_empty_tokens: true,
		};

		if input != null {
			self_.chars = input.toCharArray();
		} else {
			self_.chars = null;
		}
		self_
	}

	pub fn new(input: &java::lang::String, delim: u16) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		let mut self_ = StrTokenizer::new(input);

		self_.set_delimiter_char(delim);
		self_
	}

	pub fn new(input: &java::lang::String, delim: u16, quote: u16) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		let mut self_ = StrTokenizer::new(input, delim);

		self_.set_quote_char(quote);
		self_
	}

	pub fn new(input: &java::lang::String, delim: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		let mut self_ = StrTokenizer::new(input);

		self_.set_delimiter_string(delim);
		self_
	}

	pub fn new(input: &java::lang::String, delim: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		let mut self_ = StrTokenizer::new(input);

		self_.set_delimiter_matcher(delim);
		self_
	}

	pub fn new(input: &java::lang::String, delim: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher, quote: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		let mut self_ = StrTokenizer::new(input, delim);

		self_.set_quote_matcher(quote);
		self_
	}

	/// Unsupported ListIterator operation.
	/// @param obj this parameter ignored.
	/// @throws UnsupportedOperationException always.
	pub fn add(&self, obj: &java::lang::String) /* thrown(java.lang.UnsupportedOperationException) */ {
		return Err(UnsupportedOperationException::new("add() is unsupported"));
	}

	/// Adds a token to a list, paying attention to the parameters we've set.
	/// @param list  the list to add to.
	/// @param tok  the token to add.
	fn add_token(&self, list: &java::util::List, tok: &mut java::lang::String) {
		if StringUtils::is_empty(tok) {
			if self.is_ignore_empty_tokens() {
				return;
			}
			if self.is_empty_token_as_null() {
				tok = null;
			}
		}
		list.add(tok);
	}

	/// Checks if tokenization has been done, and if not then do it.
	fn check_tokenized(&mut self) {
		if self.tokens == null {
			if self.chars == null {
				// still call tokenize as subclass may do some work
				/* final */ let split: List = self.tokenize(null, 0, 0);
				self.tokens = split.toArray(crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY);
			} else {
				/* final */ let split: List = self.tokenize(self.chars, 0, self.chars.length);
				self.tokens = split.toArray(crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY);
			}
		}
	}

	/// Creates a new instance of this Tokenizer. The new instance is reset so
	/// that it will be at the start of the token list.
	/// If a {@link CloneNotSupportedException} is caught, return {@code null}.
	/// @return a new instance of this Tokenizer which has been reset.
	pub fn clone(&self) -> java::lang::Object {
		let r0 = 'try0: {
			return self.clone_reset();
			break 'try0 Ok(());
		};
		match r0 {
			Err(ex) if java::lang::instance_of::<CloneNotSupportedException>(ex) => {
				unimplemented!();
			},
			Err(_) => {
				unimplemented!();
			},
			Ok(_) => {
				return self.clone_reset();
			}
		}
	}

	/// Creates a new instance of this Tokenizer. The new instance is reset so that
	/// it will be at the start of the token list.
	/// @return a new instance of this Tokenizer which has been reset.
	/// @throws CloneNotSupportedException if there is a problem cloning.
	fn clone_reset(&self) -> java::lang::Object {
		// this method exists to enable 100% test coverage
		/* final */ let cloned: StrTokenizer = self.base.clone() as StrTokenizer;
		if cloned.chars != null {
			cloned.chars = cloned.chars.clone();
		}
		cloned.reset();
		return cloned;
	}

	/// Gets the String content that the tokenizer is parsing.
	/// @return the string content being parsed.
	pub fn get_content(&self) -> java::lang::String {
		if self.chars == null {
			unimplemented!();
		}
		return String::new(self.chars);
	}

	/// Gets the field delimiter matcher.
	/// @return the delimiter matcher in use.
	pub fn get_delimiter_matcher(&self) -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return self.delimMatcher;
	}

	// Ignored
	/// Gets the ignored character matcher.
	/// <p>
	/// These characters are ignored when parsing the String, unless they are
	/// within a quoted region.
	/// The default value is not to ignore anything.
	/// </p>
	/// @return the ignored matcher in use.
	pub fn get_ignored_matcher(&self) -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return self.ignored_matcher;
	}

	/// Gets the quote matcher currently in use.
	/// <p>
	/// The quote character is used to wrap data between the tokens.
	/// This enables delimiters to be entered as data.
	/// The default value is '"' (double quote).
	/// </p>
	/// @return the quote matcher in use.
	pub fn get_quote_matcher(&self) -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return self.quote_matcher;
	}

	/// Gets a copy of the full token list as an independent modifiable array.
	/// @return the tokens as a String array.
	pub fn get_token_array(&mut self) -> &[java::lang::String] {
		self.check_tokenized();
		return self.tokens.clone();
	}

	/// Gets a copy of the full token list as an independent modifiable list.
	/// @return the tokens as a String array.
	pub fn get_token_list(&mut self) -> java::util::List {
		self.check_tokenized();
		/* final */ let list: List = ArrayList::new(self.tokens.length);
		list.addAll(&Arrays::asList(self.tokens));
		return list;
	}

	/// Gets the trimmer character matcher.
	/// <p>
	/// These characters are trimmed off on each side of the delimiter
	/// until the token or quote is found.
	/// The default value is not to trim anything.
	/// </p>
	/// @return the trimmer matcher in use.
	pub fn get_trimmer_matcher(&self) -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return self.trimmer_matcher;
	}

	/// Checks whether there are any more tokens.
	/// @return true if there are more tokens.
	pub fn has_next(&mut self) -> bool {
		self.check_tokenized();
		return self.token_pos < self.tokens.length;
	}

	/// Checks whether there are any previous tokens that can be iterated to.
	/// @return true if there are previous tokens.
	pub fn has_previous(&mut self) -> bool {
		self.check_tokenized();
		return self.token_pos > 0;
	}

	/// Gets whether the tokenizer currently returns empty tokens as null.
	/// The default for this property is false.
	/// @return true if empty tokens are returned as null.
	pub fn is_empty_token_as_null(&self) -> bool {
		return self.emptyAsNull;
	}

	/// Gets whether the tokenizer currently ignores empty tokens.
	/// The default for this property is true.
	/// @return true if empty tokens are not returned.
	pub fn is_ignore_empty_tokens(&self) -> bool {
		return self.ignore_empty_tokens;
	}

	/// Checks if the characters at the index specified match the quote
	/// already matched in readNextToken().
	/// @param srcChars  the character array being tokenized.
	/// @param pos  the position to check for a quote.
	/// @param len  the length of the character array being tokenized.
	/// @param quoteStart  the start position of the matched quote, 0 if no quoting.
	/// @param quoteLen  the length of the matched quote, 0 if no quoting.
	/// @return true if a quote is matched.
	fn is_quote(&self, src_chars: &[u16], pos: i32, len: i32, quote_start: i32, quote_len: i32) -> bool {
		for i in 0..quote_len {
			if pos + i >= len || src_chars[pos + i] != src_chars[quote_start + i] {
				return false;
			}
		}
		return true;
	}

	/// Gets the next token.
	/// @return the next String token.
	/// @throws NoSuchElementException if there are no more elements.
	pub fn next(&mut self) -> java::lang::String {
		if self.has_next() {
			return self.tokens[{ let token_pos_ = self.token_pos; self.token_pos += 1; token_pos_ }];
		}
		return Err(NoSuchElementException::new());
	}

	/// Gets the index of the next token to return.
	/// @return the next token index.
	pub fn next_index(&self) -> i32 {
		return self.token_pos;
	}

	/// Gets the next token from the String.
	/// Equivalent to {@link #next()} except it returns null rather than
	/// throwing {@link NoSuchElementException} when no tokens remain.
	/// @return the next sequential token, or null when no more tokens are found.
	pub fn next_token(&mut self) -> java::lang::String {
		if self.has_next() {
			return self.tokens[{ let token_pos_ = self.token_pos; self.token_pos += 1; token_pos_ }];
		}
		unimplemented!();
	}

	/// Gets the token previous to the last returned token.
	/// @return the previous token.
	pub fn previous(&mut self) -> java::lang::String {
		if self.has_previous() {
			return self.tokens[{ self.token_pos -= 1; self.token_pos }];
		}
		return Err(NoSuchElementException::new());
	}

	/// Gets the index of the previous token.
	/// @return the previous token index.
	pub fn previous_index(&self) -> i32 {
		return self.token_pos - 1;
	}

	/// Gets the previous token from the String.
	/// @return the previous sequential token, or null when no more tokens are found.
	pub fn previous_token(&mut self) -> java::lang::String {
		if self.has_previous() {
			return self.tokens[{ self.token_pos -= 1; self.token_pos }];
		}
		unimplemented!();
	}

	/// Reads character by character through the String to get the next token.
	/// @param srcChars  the character array being tokenized.
	/// @param start  the first character of field.
	/// @param len  the length of the character array being tokenized.
	/// @param workArea  a temporary work area.
	/// @param tokenList  the list of parsed tokens.
	/// @return the starting position of the next field (the character
	/// immediately after the delimiter), or -1 if end of string found.
	fn read_next_token(&self, src_chars: &[u16], mut start: i32, len: i32, work_area: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder, token_list: &java::util::List) -> i32 {
		// field delimiter or the quote character
		while start < len {
			/* final */ let remove_len: i32 = Math::max(&self.get_ignored_matcher().is_match(src_chars, start, start, len), &self.get_trimmer_matcher().is_match(src_chars, start, start, len));
			if remove_len == 0 || self.get_delimiter_matcher().is_match(src_chars, start, start, len) > 0 || self.get_quote_matcher().is_match(src_chars, start, start, len) > 0 {
				break;
			}
			start += remove_len;
		}
		// handle reaching end
		if start >= len {
			self.add_token(token_list, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
			return -1;
		}
		// handle empty token
		/* final */ let delim_len: i32 = self.get_delimiter_matcher().is_match(src_chars, start, start, len);
		if delim_len > 0 {
			self.add_token(token_list, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
			return start + delim_len;
		}
		// handle found token
		/* final */ let quote_len: i32 = self.get_quote_matcher().is_match(src_chars, start, start, len);
		if quote_len > 0 {
			return self.read_with_quotes(src_chars, start + quote_len, len, work_area, token_list, start, quote_len);
		}
		return self.read_with_quotes(src_chars, start, len, work_area, token_list, 0, 0);
	}

	/// Reads a possibly quoted string token.
	/// @param srcChars  the character array being tokenized.
	/// @param start  the first character of field.
	/// @param len  the length of the character array being tokenized.
	/// @param workArea  a temporary work area.
	/// @param tokenList  the list of parsed tokens.
	/// @param quoteStart  the start position of the matched quote, 0 if no quoting.
	/// @param quoteLen  the length of the matched quote, 0 if no quoting.
	/// @return the starting position of the next field (the character
	/// immediately after the delimiter, or if end of string found,
	/// then the length of string.
	fn read_with_quotes(&self, src_chars: &[u16], start: i32, len: i32, work_area: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder, token_list: &java::util::List, quote_start: i32, quote_len: i32) -> i32 {
		// Loop until we've found the end of the quoted
		// string or the end of the input
		work_area.clear();
		let mut pos: i32 = start;
		let mut quoting: bool = quote_len > 0;
		let mut trim_start: i32 = 0;
		while pos < len {
			// encounter a non-quoted delimiter, or end of string
			if quoting {
				// rather than end the token.
				if self.is_quote(src_chars, pos, len, quote_start, quote_len) {
					if self.is_quote(src_chars, pos + quote_len, len, quote_start, quote_len) {
						// matched pair of quotes, thus an escaped quote
						work_area.append(src_chars, pos, quote_len)?;
						pos += quote_len * 2;
						trim_start = work_area.size();
						continue;
					}
					// end of quoting
					quoting = false;
					pos += quote_len;
					continue;
				}
			} else {
				// Not in quoting mode
				// check for delimiter, and thus end of token
				/* final */ let delim_len: i32 = self.get_delimiter_matcher().is_match(src_chars, pos, start, len);
				if delim_len > 0 {
					// return condition when end of token found
					self.add_token(token_list, &work_area.substring(0, trim_start)?);
					return pos + delim_len;
				}
				// check for quote, and thus back into quoting mode
				if quote_len > 0 && self.is_quote(src_chars, pos, len, quote_start, quote_len) {
					quoting = true;
					pos += quote_len;
					continue;
				}
				// check for ignored (outside quotes), and ignore
				/* final */ let ignored_len: i32 = self.get_ignored_matcher().is_match(src_chars, pos, start, len);
				if ignored_len > 0 {
					pos += ignored_len;
					continue;
				}
				// check for trimmed character
				// don't yet know if it's at the end, so copy to workArea
				// use trimStart to keep track of trim at the end
				/* final */ let trimmed_len: i32 = self.get_trimmer_matcher().is_match(src_chars, pos, start, len);
				if trimmed_len > 0 {
					work_area.append(src_chars, pos, trimmed_len)?;
					pos += trimmed_len;
					continue;
				}
			}
			// copy regular character from inside quotes
			work_area.append(src_chars[{ let pos_ = pos; pos += 1; pos_ }]);
			trim_start = work_area.size();
		}
		// return condition when end of string found
		self.add_token(token_list, &work_area.substring(0, trim_start)?);
		return -1;
	}

	/// Unsupported ListIterator operation.
	/// @throws UnsupportedOperationException always.
	pub fn remove(&self) /* thrown(java.lang.UnsupportedOperationException) */ {
		return Err(UnsupportedOperationException::new("remove() is unsupported"));
	}

	/// Resets this tokenizer, forgetting all parsing and iteration already completed.
	/// <p>
	/// This method allows the same tokenizer to be reused for the same String.
	/// </p>
	/// @return {@code this} instance.
	pub fn reset(&mut self) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		self.token_pos = 0;
		self.tokens = null;
		return self;
	}

	/// Reset this tokenizer, giving it a new input string to parse.
	/// In this manner you can re-use a tokenizer with the same settings
	/// on multiple input lines.
	/// @param input  the new character array to tokenize, not cloned, null sets no text to parse.
	/// @return {@code this} instance.
	pub fn reset(&mut self, input: &[u16]) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		self.reset();
		self.chars = ArrayUtils::clone(input);
		return self;
	}

	/// Reset this tokenizer, giving it a new input string to parse.
	/// In this manner you can re-use a tokenizer with the same settings
	/// on multiple input lines.
	/// @param input  the new string to tokenize, null sets no text to parse.
	/// @return {@code this} instance.
	pub fn reset(&mut self, input: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		self.reset();
		if input != null {
			self.chars = input.toCharArray();
		} else {
			self.chars = null;
		}
		return self;
	}

	/// Unsupported ListIterator operation.
	/// @param obj this parameter ignored.
	/// @throws UnsupportedOperationException always.
	pub fn set(&self, obj: &java::lang::String) /* thrown(java.lang.UnsupportedOperationException) */ {
		return Err(UnsupportedOperationException::new("set() is unsupported"));
	}

	/// Sets the field delimiter character.
	/// @param delim  the delimiter character to use.
	/// @return this, to enable chaining.
	pub fn set_delimiter_char(&mut self, delim: u16) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		return self.set_delimiter_matcher(&StrMatcher::char_matcher(delim));
	}

	/// Sets the field delimiter matcher.
	/// <p>
	/// The delimiter is used to separate one token from another.
	/// </p>
	/// @param delim  the delimiter matcher to use.
	/// @return this, to enable chaining.
	pub fn set_delimiter_matcher(&mut self, delim: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		if delim == null {
			self.delimMatcher = StrMatcher::none_matcher();
		} else {
			self.delimMatcher = delim;
		}
		return self;
	}

	/// Sets the field delimiter string.
	/// @param delim  the delimiter string to use.
	/// @return this, to enable chaining.
	pub fn set_delimiter_string(&mut self, delim: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		return self.set_delimiter_matcher(&StrMatcher::string_matcher(delim));
	}

	/// Sets whether the tokenizer should return empty tokens as null.
	/// The default for this property is false.
	/// @param emptyAsNull  whether empty tokens are returned as null.
	/// @return this, to enable chaining.
	pub fn set_empty_token_as_null(&mut self, empty_as_null: bool) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		self.emptyAsNull = empty_as_null;
		return self;
	}

	/// Sets the character to ignore.
	/// <p>
	/// This character is ignored when parsing the String, unless it is
	/// within a quoted region.
	/// @param ignored  the ignored character to use.
	/// @return this, to enable chaining.
	pub fn set_ignored_char(&mut self, ignored: u16) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		return self.set_ignored_matcher(&StrMatcher::char_matcher(ignored));
	}

	/// Sets the matcher for characters to ignore.
	/// <p>
	/// These characters are ignored when parsing the String, unless they are
	/// within a quoted region.
	/// </p>
	/// @param ignored  the ignored matcher to use, null ignored.
	/// @return {@code this} instance.
	pub fn set_ignored_matcher(&mut self, ignored: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		if ignored != null {
			self.ignoredMatcher = ignored;
		}
		return self;
	}

	/// Sets whether the tokenizer should ignore and not return empty tokens.
	/// The default for this property is true.
	/// @param ignoreEmptyTokens  whether empty tokens are not returned.
	/// @return {@code this} instance.
	pub fn set_ignore_empty_tokens(&mut self, ignore_empty_tokens: bool) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		self.ignoreEmptyTokens = ignore_empty_tokens;
		return self;
	}

	/// Sets the quote character to use.
	/// <p>
	/// The quote character is used to wrap data between the tokens.
	/// This enables delimiters to be entered as data.
	/// </p>
	/// @param quote  the quote character to use.
	/// @return {@code this} instance.
	pub fn set_quote_char(&mut self, quote: u16) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		return self.set_quote_matcher(&StrMatcher::char_matcher(quote));
	}

	/// Sets the quote matcher to use.
	/// <p>
	/// The quote character is used to wrap data between the tokens.
	/// This enables delimiters to be entered as data.
	/// </p>
	/// @param quote  the quote matcher to use, null ignored.
	/// @return {@code this} instance.
	pub fn set_quote_matcher(&mut self, quote: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		if quote != null {
			self.quoteMatcher = quote;
		}
		return self;
	}

	/// Sets the matcher for characters to trim.
	/// <p>
	/// These characters are trimmed off on each side of the delimiter
	/// until the token or quote is found.
	/// </p>
	/// @param trimmer  the trimmer matcher to use, null ignored.
	/// @return {@code this} instance.
	pub fn set_trimmer_matcher(&mut self, trimmer: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		if trimmer != null {
			self.trimmerMatcher = trimmer;
		}
		return self;
	}

	// API
	/// Gets the number of tokens found in the String.
	/// @return the number of matched tokens.
	pub fn size(&mut self) -> i32 {
		self.check_tokenized();
		return self.tokens.length;
	}

	/// Internal method to performs the tokenization.
	/// <p>
	/// Most users of this class do not need to call this method. This method
	/// will be called automatically by other (public) methods when required.
	/// </p>
	/// <p>
	/// This method exists to allow subclasses to add code before or after the
	/// tokenization. For example, a subclass could alter the character array,
	/// offset or count to be parsed, or call the tokenizer multiple times on
	/// multiple strings. It is also be possible to filter the results.
	/// </p>
	/// <p>
	/// {@link StrTokenizer} will always pass a zero offset and a count
	/// equal to the length of the array to this method, however a subclass
	/// may pass other values, or even an entirely different array.
	/// </p>
	/// @param srcChars  the character array being tokenized, may be null.
	/// @param offset  the start position within the character array, must be valid.
	/// @param count  the number of characters to tokenize, must be valid.
	/// @return the modifiable list of String tokens, unmodifiable if null array or zero count.
	fn tokenize(&self, src_chars: &[u16], offset: i32, count: i32) -> java::util::List {
		if ArrayUtils::is_empty(src_chars) {
			return Collections::emptyList();
		}
		/* final */ let buf: StrBuilder = StrBuilder::new();
		/* final */ let token_list: List = ArrayList::new();
		let mut pos: i32 = offset;
		// loop around the entire buffer
		while pos >= 0 && pos < count {
			// find next token
			pos = self.read_next_token(src_chars, pos, count, buf, token_list);
			// handle case where end of string is a delimiter
			if pos >= count {
				self.add_token(token_list, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
			}
		}
		return token_list;
	}

	/// Gets the String content that the tokenizer is parsing.
	/// @return the string content being parsed.
	pub fn to_string(&mut self) -> java::lang::String {
		if self.tokens == null {
			return "StrTokenizer[not tokenized yet]";
		}
		return "StrTokenizer" + self.get_token_list();
	}
}

impl java::util::ListIterator for StrTokenizer {}

impl java::util::Iterator for StrTokenizer {}

impl java::lang::Cloneable for StrTokenizer {}

static CSV_TOKENIZER_PROTOTYPE: crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer = StrTokenizer::new().set_delimiter_matcher(&StrMatcher::comma_matcher()).set_quote_matcher(&StrMatcher::double_quote_matcher()).set_ignored_matcher(&StrMatcher::none_matcher()).set_trimmer_matcher(&StrMatcher::trim_matcher()).set_empty_token_as_null(false).set_ignore_empty_tokens(false);

static TSV_TOKENIZER_PROTOTYPE: crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer = StrTokenizer::new().set_delimiter_matcher(&StrMatcher::tab_matcher()).set_quote_matcher(&StrMatcher::double_quote_matcher()).set_ignored_matcher(&StrMatcher::none_matcher()).set_trimmer_matcher(&StrMatcher::trim_matcher()).set_empty_token_as_null(false).set_ignore_empty_tokens(false);