use java::io::IOException;
use java::io::Reader;
use java::io::Serializable;
use java::io::Writer;
use java::nio::CharBuffer;
use java::util::Arrays;
use java::util::Iterator;
use java::util::List;
use java::util::Objects;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::char_utils::CharUtils;
use crate::org::apache::commons::lang3::object_utils::ObjectUtils;
use crate::org::apache::commons::lang3::string_utils::StringUtils;
use crate::org::apache::commons::lang3::strings::Strings;
use crate::org::apache::commons::lang3::builder::builder::Builder;

/// Builds a string from constituent parts providing a more flexible and powerful API
/// than StringBuffer.
/// <p>
/// The main differences from StringBuffer/StringBuilder are:
/// </p>
/// <ul>
/// <li>Not synchronized</li>
/// <li>Not final</li>
/// <li>Subclasses have direct access to character array</li>
/// <li>Additional methods
/// <ul>
/// <li>appendWithSeparators - adds an array of values, with a separator</li>
/// <li>appendPadding - adds a length padding characters</li>
/// <li>appendFixedLength - adds a fixed width field to the builder</li>
/// <li>toCharArray/getChars - simpler ways to get a range of the character array</li>
/// <li>delete - delete char or string</li>
/// <li>replace - search and replace for a char or string</li>
/// <li>leftString/rightString/midString - substring without exceptions</li>
/// <li>contains - whether the builder contains a char or string</li>
/// <li>size/clear/isEmpty - collections style API methods</li>
/// </ul>
/// </li>
/// <li>Views
/// <ul>
/// <li>asTokenizer - uses the internal buffer as the source of a StrTokenizer</li>
/// <li>asReader - uses the internal buffer as the source of a Reader</li>
/// <li>asWriter - allows a Writer to write directly to the internal buffer</li>
/// </ul>
/// </li>
/// </ul>
/// <p>
/// The aim has been to provide an API that mimics very closely what StringBuffer
/// provides, but with additional methods. It should be noted that some edge cases,
/// with invalid indices or null input, have been altered - see individual methods.
/// The biggest of these changes is that by default, null will not output the text
/// 'null'. This can be controlled by a property, {@link #setNullText(String)}.
/// </p>
/// <p>
/// Prior to 3.0, this class implemented Cloneable but did not implement the
/// clone method so could not be used. From 3.0 onwards it no longer implements
/// the interface.
/// </p>
/// @since 2.2
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/TextStringBuilder.html">
/// TextStringBuilder</a>.
pub struct StrBuilder {
	buffer: &[u16],
	size: i32,
	new_line: java::lang::String,
	null_text: java::lang::String,
}

impl StrBuilder {
	const CAPACITY: i32 = 32;

	const serialVersionUID: i64 = 7628716375283629643;

	pub fn new() -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		let mut self_ = StrBuilder::new(crate::org::apache::commons::lang3::text::str_builder::StrBuilder::CAPACITY);
		self_
	}

	pub fn new(mut initial_capacity: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		let mut self_ = StrBuilder {
			buffer: null,
			size: 0,
			new_line: null,
			null_text: null,
		};

		if initial_capacity <= 0 {
			initial_capacity = crate::org::apache::commons::lang3::text::str_builder::StrBuilder::CAPACITY;
		}
		self_.buffer = &[None; initial_capacity];
		self_
	}

	pub fn new(str: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		let mut self_ = StrBuilder {
			buffer: null,
			size: 0,
			new_line: null,
			null_text: null,
		};

		if str == null {
			self_.buffer = &[None; crate::org::apache::commons::lang3::text::str_builder::StrBuilder::CAPACITY];
		} else {
			self_.buffer = &[None; str.length() + crate::org::apache::commons::lang3::text::str_builder::StrBuilder::CAPACITY];
			self_.append(str);
		}
		self_
	}

	/// Internal data storage.
	/// Current size of the buffer.
	/// Appends a boolean value to the string builder.
	/// @param value  the value to append
	/// @return this, to enable chaining
	pub fn append(&mut self, value: bool) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if value {
			self.ensure_capacity(self.size + 4);
			self.buffer[{ let size_ = self.size; self.size += 1; size_ }] = 't';
			self.buffer[{ let size_ = self.size; self.size += 1; size_ }] = 'r';
			self.buffer[{ let size_ = self.size; self.size += 1; size_ }] = 'u';
		} else {
			self.ensure_capacity(self.size + 5);
			self.buffer[{ let size_ = self.size; self.size += 1; size_ }] = 'f';
			self.buffer[{ let size_ = self.size; self.size += 1; size_ }] = 'a';
			self.buffer[{ let size_ = self.size; self.size += 1; size_ }] = 'l';
			self.buffer[{ let size_ = self.size; self.size += 1; size_ }] = 's';
		}
		self.buffer[{ let size_ = self.size; self.size += 1; size_ }] = 'e';
		return self;
	}

	/// Appends a char value to the string builder.
	/// @param ch  the value to append
	/// @return this, to enable chaining
	/// @since 3.0
	pub fn append(&mut self, ch: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		/* final */ let len: i32 = self.length();
		self.ensure_capacity(len + 1);
		self.buffer[{ let size_ = self.size; self.size += 1; size_ }] = ch;
		return self;
	}

	/// Appends a char array to the string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param chars  the char array to append
	/// @return this, to enable chaining
	pub fn append(&mut self, chars: &[u16]) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if chars == null {
			return self.append_null();
		}
		/* final */ let str_len: i32 = chars.length;
		if str_len > 0 {
			/* final */ let len: i32 = self.length();
			self.ensure_capacity(len + str_len);
			System::arraycopy(chars, 0, self.buffer, len, str_len);
			self.size += str_len;
		}
		return self;
	}

	/// Appends a char array to the string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param chars  the char array to append
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param length  the length to append, must be valid
	/// @return this, to enable chaining
	pub fn append(&mut self, chars: &[u16], start_index: i32, length: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if chars == null {
			return self.append_null();
		}
		if start_index < 0 || start_index > chars.length {
			return Err(StringIndexOutOfBoundsException::new("Invalid startIndex: " + length));
		}
		if length < 0 || start_index + length > chars.length {
			return Err(StringIndexOutOfBoundsException::new("Invalid length: " + length));
		}
		if length > 0 {
			/* final */ let len: i32 = self.length();
			self.ensure_capacity(len + length);
			System::arraycopy(chars, start_index, self.buffer, len, length);
			self.size += length;
		}
		return self;
	}

	/// Appends the contents of a char buffer to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param buf  the char buffer to append
	/// @return this, to enable chaining
	/// @since 3.4
	pub fn append(&mut self, buf: &java::nio::CharBuffer) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if buf == null {
			return self.append_null();
		}
		if buf.hasArray() {
			/* final */ let length: i32 = buf.remaining();
			/* final */ let len: i32 = self.length();
			self.ensure_capacity(len + length);
			System::arraycopy(&buf.array(), buf.arrayOffset() + buf.position(), self.buffer, len, length);
			self.size += length;
		} else {
			self.append(&buf.toString());
		}
		return self;
	}

	/// Appends the contents of a char buffer to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param buf  the char buffer to append
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param length  the length to append, must be valid
	/// @return this, to enable chaining
	/// @since 3.4
	pub fn append(&mut self, buf: &java::nio::CharBuffer, start_index: i32, length: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if buf == null {
			return self.append_null();
		}
		if buf.hasArray() {
			/* final */ let total_length: i32 = buf.remaining();
			if start_index < 0 || start_index > total_length {
				return Err(StringIndexOutOfBoundsException::new("startIndex must be valid"));
			}
			if length < 0 || start_index + length > total_length {
				return Err(StringIndexOutOfBoundsException::new("length must be valid"));
			}
			/* final */ let len: i32 = self.length();
			self.ensure_capacity(len + length);
			System::arraycopy(&buf.array(), buf.arrayOffset() + buf.position() + start_index, self.buffer, len, length);
			self.size += length;
		} else {
			self.append(&buf.toString(), start_index, length);
		}
		return self;
	}

	/// Appends a CharSequence to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param seq  the CharSequence to append
	/// @return this, to enable chaining
	/// @since 3.0
	pub fn append(&mut self, seq: &java::lang::CharSequence) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if seq == null {
			return self.append_null();
		}
		if java::lang::instance_of::<StrBuilder>(seq) {
			return self.append(seq as StrBuilder);
		}
		if java::lang::instance_of::<StringBuilder>(seq) {
			return self.append(seq as StringBuilder);
		}
		if java::lang::instance_of::<StringBuffer>(seq) {
			return self.append(seq as StringBuffer);
		}
		if java::lang::instance_of::<CharBuffer>(seq) {
			return self.append(seq as CharBuffer);
		}
		return self.append(&seq.toString());
	}

	/// Appends part of a CharSequence to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param seq  the CharSequence to append
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param length  the length to append, must be valid
	/// @return this, to enable chaining
	/// @since 3.0
	pub fn append(&mut self, seq: &java::lang::CharSequence, start_index: i32, length: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if seq == null {
			return self.append_null();
		}
		return self.append(&seq.toString(), start_index, length)?;
	}

	/// Appends a double value to the string builder using {@code String.valueOf}.
	/// @param value  the value to append
	/// @return this, to enable chaining
	pub fn append(&mut self, value: f64) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(&String::valueOf(value));
	}

	/// Appends a float value to the string builder using {@code String.valueOf}.
	/// @param value  the value to append
	/// @return this, to enable chaining
	pub fn append(&mut self, value: f32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(&String::valueOf(value));
	}

	/// Appends an int value to the string builder using {@code String.valueOf}.
	/// @param value  the value to append
	/// @return this, to enable chaining
	pub fn append(&mut self, value: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(&String::valueOf(value));
	}

	/// Appends a long value to the string builder using {@code String.valueOf}.
	/// @param value  the value to append
	/// @return this, to enable chaining
	pub fn append(&mut self, value: i64) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(&String::valueOf(value));
	}

	/// Appends an object to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param obj  the object to append
	/// @return this, to enable chaining
	pub fn append(&mut self, obj: &java::lang::Object) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if obj == null {
			return self.append_null();
		}
		if java::lang::instance_of::<CharSequence>(obj) {
			return self.append(obj as CharSequence);
		}
		return self.append(&obj.toString());
	}

	/// Appends another string builder to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str  the string builder to append
	/// @return this, to enable chaining
	pub fn append(&mut self, str: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if str == null {
			return self.append_null();
		}
		/* final */ let str_len: i32 = str.length();
		if str_len > 0 {
			/* final */ let len: i32 = self.length();
			self.ensure_capacity(len + str_len);
			System::arraycopy(str.buffer, 0, self.buffer, len, str_len);
			self.size += str_len;
		}
		return self;
	}

	/// Appends part of a string builder to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str  the string to append
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param length  the length to append, must be valid
	/// @return this, to enable chaining
	pub fn append(&mut self, str: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder, start_index: i32, length: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if str == null {
			return self.append_null();
		}
		if start_index < 0 || start_index > str.length() {
			return Err(StringIndexOutOfBoundsException::new("startIndex must be valid"));
		}
		if length < 0 || start_index + length > str.length() {
			return Err(StringIndexOutOfBoundsException::new("length must be valid"));
		}
		if length > 0 {
			/* final */ let len: i32 = self.length();
			self.ensure_capacity(len + length);
			str.get_chars(start_index, start_index + length, self.buffer, len)?;
			self.size += length;
		}
		return self;
	}

	/// Appends a string to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str  the string to append
	/// @return this, to enable chaining
	pub fn append(&mut self, str: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if str == null {
			return self.append_null();
		}
		/* final */ let str_len: i32 = str.length();
		if str_len > 0 {
			/* final */ let len: i32 = self.length();
			self.ensure_capacity(len + str_len);
			str.getChars(0, str_len, self.buffer, len);
			self.size += str_len;
		}
		return self;
	}

	/// Appends part of a string to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str  the string to append
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param length  the length to append, must be valid
	/// @return this, to enable chaining
	pub fn append(&mut self, str: &java::lang::String, start_index: i32, length: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if str == null {
			return self.append_null();
		}
		if start_index < 0 || start_index > str.length() {
			return Err(StringIndexOutOfBoundsException::new("startIndex must be valid"));
		}
		if length < 0 || start_index + length > str.length() {
			return Err(StringIndexOutOfBoundsException::new("length must be valid"));
		}
		if length > 0 {
			/* final */ let len: i32 = self.length();
			self.ensure_capacity(len + length);
			str.getChars(start_index, start_index + length, self.buffer, len);
			self.size += length;
		}
		return self;
	}

	/// Calls {@link String#format(String, Object...)} and appends the result.
	/// @param format the format string
	/// @param objs the objects to use in the format string
	/// @return {@code this} to enable chaining
	/// @see String#format(String, Object...)
	/// @since 3.2
	pub fn append(&mut self, format: &java::lang::String, objs: &[java::lang::Object]) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(&String::format(format, objs));
	}

	/// Appends a string buffer to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str  the string buffer to append
	/// @return this, to enable chaining
	pub fn append(&mut self, str: &java::lang::StringBuffer) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if str == null {
			return self.append_null();
		}
		/* final */ let str_len: i32 = str.length();
		if str_len > 0 {
			/* final */ let len: i32 = self.length();
			self.ensure_capacity(len + str_len);
			str.getChars(0, str_len, self.buffer, len);
			self.size += str_len;
		}
		return self;
	}

	/// Appends part of a string buffer to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str  the string to append
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param length  the length to append, must be valid
	/// @return this, to enable chaining
	pub fn append(&mut self, str: &java::lang::StringBuffer, start_index: i32, length: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if str == null {
			return self.append_null();
		}
		if start_index < 0 || start_index > str.length() {
			return Err(StringIndexOutOfBoundsException::new("startIndex must be valid"));
		}
		if length < 0 || start_index + length > str.length() {
			return Err(StringIndexOutOfBoundsException::new("length must be valid"));
		}
		if length > 0 {
			/* final */ let len: i32 = self.length();
			self.ensure_capacity(len + length);
			str.getChars(start_index, start_index + length, self.buffer, len);
			self.size += length;
		}
		return self;
	}

	/// Appends a StringBuilder to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str the StringBuilder to append
	/// @return this, to enable chaining
	/// @since 3.2
	pub fn append(&mut self, str: &java::lang::StringBuilder) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if str == null {
			return self.append_null();
		}
		/* final */ let str_len: i32 = str.length();
		if str_len > 0 {
			/* final */ let len: i32 = self.length();
			self.ensure_capacity(len + str_len);
			str.getChars(0, str_len, self.buffer, len);
			self.size += str_len;
		}
		return self;
	}

	/// Appends part of a StringBuilder to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str the StringBuilder to append
	/// @param startIndex the start index, inclusive, must be valid
	/// @param length the length to append, must be valid
	/// @return this, to enable chaining
	/// @since 3.2
	pub fn append(&mut self, str: &java::lang::StringBuilder, start_index: i32, length: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if str == null {
			return self.append_null();
		}
		if start_index < 0 || start_index > str.length() {
			return Err(StringIndexOutOfBoundsException::new("startIndex must be valid"));
		}
		if length < 0 || start_index + length > str.length() {
			return Err(StringIndexOutOfBoundsException::new("length must be valid"));
		}
		if length > 0 {
			/* final */ let len: i32 = self.length();
			self.ensure_capacity(len + length);
			str.getChars(start_index, start_index + length, self.buffer, len);
			self.size += length;
		}
		return self;
	}

	/// Appends each item in an iterable to the builder without any separators.
	/// Appending a null iterable will have no effect.
	/// Each object is appended using {@link #append(Object)}.
	/// @param iterable  the iterable to append
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn append_all(&self, iterable: &java::lang::Iterable) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if iterable != null {
			iterable.forEach(self::append);
		}
		return self;
	}

	/// Appends each item in an iterator to the builder without any separators.
	/// Appending a null iterator will have no effect.
	/// Each object is appended using {@link #append(Object)}.
	/// @param it  the iterator to append
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn append_all(&self, it: &java::util::Iterator) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if it != null {
			it.forEachRemaining(self::append);
		}
		return self;
	}

	/// Appends each item in an array to the builder without any separators.
	/// Appending a null array will have no effect.
	/// Each object is appended using {@link #append(Object)}.
	/// @param <T>  the element type
	/// @param array  the array to append
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn append_all<T>(&mut self, array: &[T]) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		/* 
	         * @SuppressWarnings used to hide warning about vararg usage. We cannot
	         * use @SafeVarargs, since this method is not final. Using @SuppressWarnings
	         * is fine, because it isn't inherited by subclasses, so each subclass must
	         * vouch for itself whether its use of 'array' is safe.
	         */ 
		if ArrayUtils::is_not_empty(array) {
			for /* final */ element in array {
				self.append(element);
			}
		}
		return self;
	}

	/// Appends an object to the builder padding on the left to a fixed width.
	/// The {@code String.valueOf} of the {@code int} value is used.
	/// If the formatted value is larger than the length, the left-hand side side is lost.
	/// @param value  the value to append
	/// @param width  the fixed field width, zero or negative has no effect
	/// @param padChar  the pad character to use
	/// @return this, to enable chaining
	pub fn append_fixed_width_pad_left(&mut self, value: i32, width: i32, pad_char: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append_fixed_width_pad_left(&String::valueOf(value), width, pad_char);
	}

	/// Appends an object to the builder padding on the left to a fixed width.
	/// The {@code toString} of the object is used.
	/// If the object is larger than the length, the left-hand side side is lost.
	/// If the object is null, the null text value is used.
	/// @param obj  the object to append, null uses null text
	/// @param width  the fixed field width, zero or negative has no effect
	/// @param padChar  the pad character to use
	/// @return this, to enable chaining
	pub fn append_fixed_width_pad_left(&mut self, obj: &java::lang::Object, width: i32, pad_char: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if width > 0 {
			self.ensure_capacity(self.size + width);
			let mut str: String = ObjectUtils::to_string(obj, self::getNullText);
			if str == null {
				str = crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
			}
			/* final */ let str_len: i32 = str.length();
			if str_len >= width {
				str.getChars(str_len - width, str_len, self.buffer, self.size);
			} else {
				/* final */ let pad_len: i32 = width - str_len;
				/* final */ let to_index: i32 = self.size + pad_len;
				Arrays::fill(self.buffer, self.size, to_index, pad_char);
				str.getChars(0, str_len, self.buffer, to_index);
			}
			self.size += width;
		}
		return self;
	}

	/// Appends an object to the builder padding on the right to a fixed length.
	/// The {@code String.valueOf} of the {@code int} value is used.
	/// If the object is larger than the length, the right-hand side side is lost.
	/// @param value  the value to append
	/// @param width  the fixed field width, zero or negative has no effect
	/// @param padChar  the pad character to use
	/// @return this, to enable chaining
	pub fn append_fixed_width_pad_right(&mut self, value: i32, width: i32, pad_char: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append_fixed_width_pad_right(&String::valueOf(value), width, pad_char);
	}

	/// Appends an object to the builder padding on the right to a fixed length.
	/// The {@code toString} of the object is used.
	/// If the object is larger than the length, the right-hand side side is lost.
	/// If the object is null, null text value is used.
	/// @param obj  the object to append, null uses null text
	/// @param width  the fixed field width, zero or negative has no effect
	/// @param padChar  the pad character to use
	/// @return this, to enable chaining
	pub fn append_fixed_width_pad_right(&mut self, obj: &java::lang::Object, width: i32, pad_char: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if width > 0 {
			self.ensure_capacity(self.size + width);
			let mut str: String = ObjectUtils::to_string(obj, self::getNullText);
			if str == null {
				str = crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
			}
			/* final */ let str_len: i32 = str.length();
			if str_len >= width {
				str.getChars(0, width, self.buffer, self.size);
			} else {
				str.getChars(0, str_len, self.buffer, self.size);
				/* final */ let from_index: i32 = self.size + str_len;
				Arrays::fill(self.buffer, from_index, from_index + width - str_len, pad_char);
			}
			self.size += width;
		}
		return self;
	}

	/// Appends a boolean value followed by a new line to the string builder.
	/// @param value  the value to append
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, value: bool) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(value).append_new_line();
	}

	/// Appends a char value followed by a new line to the string builder.
	/// @param ch  the value to append
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, ch: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(ch).append_new_line();
	}

	/// Appends a char array followed by a new line to the string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param chars  the char array to append
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, chars: &[u16]) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(chars).append_new_line();
	}

	/// Appends a char array followed by a new line to the string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param chars  the char array to append
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param length  the length to append, must be valid
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, chars: &[u16], start_index: i32, length: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(chars, start_index, length)?.append_new_line();
	}

	/// Appends a double value followed by a new line to the string builder using {@code String.valueOf}.
	/// @param value  the value to append
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, value: f64) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(value).append_new_line();
	}

	/// Appends a float value followed by a new line to the string builder using {@code String.valueOf}.
	/// @param value  the value to append
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, value: f32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(value).append_new_line();
	}

	/// Appends an int value followed by a new line to the string builder using {@code String.valueOf}.
	/// @param value  the value to append
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, value: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(value).append_new_line();
	}

	/// Appends a long value followed by a new line to the string builder using {@code String.valueOf}.
	/// @param value  the value to append
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, value: i64) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(value).append_new_line();
	}

	/// Appends an object followed by a new line to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param obj  the object to append
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, obj: &java::lang::Object) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(obj).append_new_line();
	}

	/// Appends another string builder followed by a new line to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str  the string builder to append
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, str: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(str).append_new_line();
	}

	/// Appends part of a string builder followed by a new line to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str  the string to append
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param length  the length to append, must be valid
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, str: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder, start_index: i32, length: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(str, start_index, length)?.append_new_line();
	}

	/// Appends a string followed by a new line to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str  the string to append
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, str: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(str).append_new_line();
	}

	/// Appends part of a string followed by a new line to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str  the string to append
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param length  the length to append, must be valid
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, str: &java::lang::String, start_index: i32, length: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(str, start_index, length)?.append_new_line();
	}

	/// Calls {@link String#format(String, Object...)} and appends the result.
	/// @param format the format string
	/// @param objs the objects to use in the format string
	/// @return {@code this} to enable chaining
	/// @see String#format(String, Object...)
	/// @since 3.2
	pub fn appendln(&mut self, format: &java::lang::String, objs: &[java::lang::Object]) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(format, objs).append_new_line();
	}

	/// Appends a string buffer followed by a new line to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str  the string buffer to append
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, str: &java::lang::StringBuffer) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(str).append_new_line();
	}

	/// Appends part of a string buffer followed by a new line to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str  the string to append
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param length  the length to append, must be valid
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn appendln(&mut self, str: &java::lang::StringBuffer, start_index: i32, length: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(str, start_index, length)?.append_new_line();
	}

	/// Appends a string builder followed by a new line to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str  the string builder to append
	/// @return this, to enable chaining
	/// @since 3.2
	pub fn appendln(&mut self, str: &java::lang::StringBuilder) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(str).append_new_line();
	}

	/// Appends part of a string builder followed by a new line to this string builder.
	/// Appending null will call {@link #appendNull()}.
	/// @param str  the string builder to append
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param length  the length to append, must be valid
	/// @return this, to enable chaining
	/// @since 3.2
	pub fn appendln(&mut self, str: &java::lang::StringBuilder, start_index: i32, length: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append(str, start_index, length)?.append_new_line();
	}

	/// Appends this builder's new line string to this builder.
	/// <p>
	/// By default, the new line is the system default from {@link System#lineSeparator()}.
	/// </p>
	/// <p>
	/// The new line string can be changed using {@link #setNewLineText(String)}. For example, you can use this to force the output to always use Unix line
	/// endings even when on Windows.
	/// </p>
	/// @return {@code this} instance.
	/// @see #getNewLineText()
	/// @see #setNewLineText(String)
	pub fn append_new_line(&mut self) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if self.new_line == null {
			self.append(&System::lineSeparator());
			return self;
		}
		return self.append(self.new_line);
	}

	/// Appends the text representing {@code null} to this string builder.
	/// @return this, to enable chaining
	pub fn append_null(&mut self) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if self.null_text == null {
			return self;
		}
		return self.append(self.null_text);
	}

	/// Appends the pad character to the builder the specified number of times.
	/// @param length  the length to append, negative means no append
	/// @param padChar  the character to append
	/// @return this, to enable chaining
	pub fn append_padding(&mut self, length: i32, pad_char: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if length >= 0 {
			self.ensure_capacity(self.size + length);
			for i in 0..length {
				self.buffer[{ let size_ = self.size; self.size += 1; size_ }] = pad_char;
			}
		}
		return self;
	}

	/// Appends a separator if the builder is currently non-empty.
	/// The separator is appended using {@link #append(char)}.
	/// <p>
	/// This method is useful for adding a separator each time around the
	/// loop except the first.
	/// </p>
	/// <pre>
	/// for (Iterator it = list.iterator(); it.hasNext(); ) {
	/// appendSeparator(',');
	/// append(it.next());
	/// }
	/// </pre>
	/// Note that for this simple example, you should use
	/// {@link #appendWithSeparators(Iterable, String)}.
	/// @param separator  the separator to use
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn append_separator(&mut self, separator: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if self.is_not_empty() {
			self.append(separator);
		}
		return self;
	}

	/// Append one of both separators to the builder
	/// If the builder is currently empty it will append the defaultIfEmpty-separator
	/// Otherwise it will append the standard-separator
	/// The separator is appended using {@link #append(char)}.
	/// @param standard the separator if builder is not empty
	/// @param defaultIfEmpty the separator if builder is empty
	/// @return this, to enable chaining
	/// @since 2.5
	pub fn append_separator(&mut self, standard: u16, default_if_empty: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if self.is_not_empty() {
			self.append(standard);
		} else {
			self.append(default_if_empty);
		}
		return self;
	}

	/// Appends a separator to the builder if the loop index is greater than zero.
	/// The separator is appended using {@link #append(char)}.
	/// <p>
	/// This method is useful for adding a separator each time around the
	/// loop except the first.
	/// </p>
	/// <pre>{@code
	/// for (int i = 0; i < list.size(); i++) {
	/// appendSeparator(",", i);
	/// append(list.get(i));
	/// }
	/// }
	/// </pre>
	/// Note that for this simple example, you should use
	/// {@link #appendWithSeparators(Iterable, String)}.
	/// @param separator  the separator to use
	/// @param loopIndex  the loop index
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn append_separator(&mut self, separator: u16, loop_index: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if loop_index > 0 {
			self.append(separator);
		}
		return self;
	}

	/// Appends a separator if the builder is currently non-empty.
	/// Appending a null separator will have no effect.
	/// The separator is appended using {@link #append(String)}.
	/// <p>
	/// This method is useful for adding a separator each time around the
	/// loop except the first.
	/// </p>
	/// <pre>
	/// for (Iterator it = list.iterator(); it.hasNext(); ) {
	/// appendSeparator(",");
	/// append(it.next());
	/// }
	/// </pre>
	/// <p>
	/// Note that for this simple example, you should use
	/// {@link #appendWithSeparators(Iterable, String)}.
	/// </p>
	/// @param separator  the separator to use, null means no separator
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn append_separator(&mut self, separator: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.append_separator(separator, null);
	}

	/// Appends a separator to the builder if the loop index is greater than zero.
	/// Appending a null separator will have no effect.
	/// The separator is appended using {@link #append(String)}.
	/// <p>
	/// This method is useful for adding a separator each time around the
	/// loop except the first.
	/// </p>
	/// <pre>{@code
	/// for (int i = 0; i < list.size(); i++) {
	/// appendSeparator(",", i);
	/// append(list.get(i));
	/// }
	/// }</pre>
	/// Note that for this simple example, you should use
	/// {@link #appendWithSeparators(Iterable, String)}.
	/// @param separator  the separator to use, null means no separator
	/// @param loopIndex  the loop index
	/// @return this, to enable chaining
	/// @since 2.3
	pub fn append_separator(&mut self, separator: &java::lang::String, loop_index: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if separator != null && loop_index > 0 {
			self.append(separator);
		}
		return self;
	}

	/// Appends one of both separators to the StrBuilder.
	/// If the builder is currently empty it will append the defaultIfEmpty-separator
	/// Otherwise it will append the standard-separator
	/// Appending a null separator will have no effect.
	/// The separator is appended using {@link #append(String)}.
	/// <p>
	/// This method is for example useful for constructing queries
	/// </p>
	/// <pre>
	/// StrBuilder whereClause = new StrBuilder();
	/// if (searchCommand.getPriority() != null) {
	/// whereClause.appendSeparator(" and", " where");
	/// whereClause.append(" priority = ?")
	/// }
	/// if (searchCommand.getComponent() != null) {
	/// whereClause.appendSeparator(" and", " where");
	/// whereClause.append(" component = ?")
	/// }
	/// selectClause.append(whereClause)
	/// </pre>
	/// @param standard the separator if builder is not empty, null means no separator
	/// @param defaultIfEmpty the separator if builder is empty, null means no separator
	/// @return this, to enable chaining
	/// @since 2.5
	pub fn append_separator(&mut self, standard: &java::lang::String, default_if_empty: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		/* final */ let str: String = if self.is_empty() { default_if_empty } else { standard };
		if str != null {
			self.append(str);
		}
		return self;
	}

	/// Appends current contents of this {@link StrBuilder} to the
	/// provided {@link Appendable}.
	/// <p>
	/// This method tries to avoid doing any extra copies of contents.
	/// </p>
	/// @param appendable  the appendable to append data to
	/// @throws IOException  if an I/O error occurs
	/// @since 3.4
	/// @see #readFrom(Readable)
	pub fn append_to(&self, appendable: &java::lang::Appendable) /* thrown(java.io.IOException) */ {
		if java::lang::instance_of::<Writer>(appendable) {
			(appendable as Writer).write(self.buffer, 0, self.size);
		} else if java::lang::instance_of::<StringBuilder>(appendable) {
			(appendable as StringBuilder).append(self.buffer, 0, self.size);
		} else if java::lang::instance_of::<StringBuffer>(appendable) {
			(appendable as StringBuffer).append(self.buffer, 0, self.size);
		} else if java::lang::instance_of::<CharBuffer>(appendable) {
			(appendable as CharBuffer).put(self.buffer, 0, self.size);
		} else {
			appendable.append(self);
		}
	}

	/// Appends an iterable placing separators between each value, but
	/// not before the first or after the last.
	/// Appending a null iterable will have no effect.
	/// Each object is appended using {@link #append(Object)}.
	/// @param iterable  the iterable to append
	/// @param separator  the separator to use, null means no separator
	/// @return this, to enable chaining
	pub fn append_with_separators(&mut self, iterable: &java::lang::Iterable, separator: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if iterable != null {
			/* final */ let sep: String = Objects::toString(separator, "");
			/* final */ let it: Iterator = iterable.iterator();
			while it.hasNext() {
				self.append(&it.next());
				if it.hasNext() {
					self.append(sep);
				}
			}
		}
		return self;
	}

	/// Appends an iterator placing separators between each value, but
	/// not before the first or after the last.
	/// Appending a null iterator will have no effect.
	/// Each object is appended using {@link #append(Object)}.
	/// @param it  the iterator to append
	/// @param separator  the separator to use, null means no separator
	/// @return this, to enable chaining
	pub fn append_with_separators(&mut self, it: &java::util::Iterator, separator: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if it != null {
			/* final */ let sep: String = Objects::toString(separator, "");
			while it.hasNext() {
				self.append(&it.next());
				if it.hasNext() {
					self.append(sep);
				}
			}
		}
		return self;
	}

	/// Appends an array placing separators between each value, but
	/// not before the first or after the last.
	/// Appending a null array will have no effect.
	/// Each object is appended using {@link #append(Object)}.
	/// @param array  the array to append
	/// @param separator  the separator to use, null means no separator
	/// @return this, to enable chaining
	pub fn append_with_separators(&mut self, array: &[java::lang::Object], separator: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if array != null && array.length > 0 {
			/* final */ let sep: String = Objects::toString(separator, "");
			self.append(array[0]);
			for i in 1..array.length {
				self.append(sep);
				self.append(array[i]);
			}
		}
		return self;
	}

	/// Gets the contents of this builder as a Reader.
	/// <p>
	/// This method allows the contents of the builder to be read
	/// using any standard method that expects a Reader.
	/// </p>
	/// <p>
	/// To use, simply create a {@link StrBuilder}, populate it with
	/// data, call {@code asReader}, and then read away.
	/// </p>
	/// <p>
	/// The internal character array is shared between the builder and the reader.
	/// This allows you to append to the builder after creating the reader,
	/// and the changes will be picked up.
	/// Note however, that no synchronization occurs, so you must perform
	/// all operations with the builder and the reader in one thread.
	/// </p>
	/// <p>
	/// The returned reader supports marking, and ignores the flush method.
	/// </p>
	/// @return a reader that reads from this builder
	pub fn as_reader(&self) -> java::io::Reader {
		return StrBuilderReader::new();
	}

	/// Creates a tokenizer that can tokenize the contents of this builder.
	/// <p>
	/// This method allows the contents of this builder to be tokenized.
	/// The tokenizer will be setup by default to tokenize on space, tab,
	/// newline and formfeed (as per StringTokenizer). These values can be
	/// changed on the tokenizer class, before retrieving the tokens.
	/// </p>
	/// <p>
	/// The returned tokenizer is linked to this builder. You may intermix
	/// calls to the builder and tokenizer within certain limits, however
	/// there is no synchronization. Once the tokenizer has been used once,
	/// it must be {@link StrTokenizer#reset() reset} to pickup the latest
	/// changes in the builder. For example:
	/// </p>
	/// <pre>
	/// StrBuilder b = new StrBuilder();
	/// b.append("a b ");
	/// StrTokenizer t = b.asTokenizer();
	/// String[] tokens1 = t.getTokenArray();  // returns a,b
	/// b.append("c d ");
	/// String[] tokens2 = t.getTokenArray();  // returns a,b (c and d ignored)
	/// t.reset();              // reset causes builder changes to be picked up
	/// String[] tokens3 = t.getTokenArray();  // returns a,b,c,d
	/// </pre>
	/// <p>
	/// In addition to simply intermixing appends and tokenization, you can also
	/// call the set methods on the tokenizer to alter how it tokenizes. Just
	/// remember to call reset when you want to pickup builder changes.
	/// </p>
	/// <p>
	/// Calling {@link StrTokenizer#reset(String)} or {@link StrTokenizer#reset(char[])}
	/// with a non-null value will break the link with the builder.
	/// </p>
	/// @return a tokenizer that is linked to this builder
	pub fn as_tokenizer(&self) -> crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer {
		return StrBuilderTokenizer::new();
	}

	/// Gets this builder as a Writer that can be written to.
	/// <p>
	/// This method allows you to populate the contents of the builder
	/// using any standard method that takes a Writer.
	/// </p>
	/// <p>
	/// To use, simply create a {@link StrBuilder},
	/// call {@code asWriter}, and populate away. The data is available
	/// at any time using the methods of the {@link StrBuilder}.
	/// </p>
	/// <p>
	/// The internal character array is shared between the builder and the writer.
	/// This allows you to intermix calls that append to the builder and
	/// write using the writer and the changes will be occur correctly.
	/// Note however, that no synchronization occurs, so you must perform
	/// all operations with the builder and the writer in one thread.
	/// </p>
	/// <p>
	/// The returned writer ignores the close and flush methods.
	/// </p>
	/// @return a writer that populates this builder
	pub fn as_writer(&self) -> java::io::Writer {
		return StrBuilderWriter::new();
	}

	/// Implement the {@link Builder} interface.
	/// @return the builder as a String
	/// @since 3.2
	/// @see #toString()
	pub fn build(&self) -> java::lang::String {
		return self.to_string();
	}

	/// Gets the current size of the internal character array buffer.
	/// @return the capacity
	pub fn capacity(&self) -> i32 {
		return self.buffer.length;
	}

	/// Gets the character at the specified index.
	/// @see #setCharAt(int, char)
	/// @see #deleteCharAt(int)
	/// @param index  the index to retrieve, must be valid
	/// @return the character at the index
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn char_at(&self, index: i32) -> u16 {
		if index < 0 || index >= self.length() {
			return Err(StringIndexOutOfBoundsException::new(index));
		}
		return self.buffer[index];
	}

	/// Clears the string builder (convenience Collections API style method).
	/// <p>
	/// This method does not reduce the size of the internal character buffer.
	/// To do that, call {@code clear()} followed by {@link #minimizeCapacity()}.
	/// </p>
	/// <p>
	/// This method is the same as {@link #setLength(int)} called with zero
	/// and is provided to match the API of Collections.
	/// </p>
	/// @return this, to enable chaining
	pub fn clear(&mut self) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		self.size = 0;
		return self;
	}

	/// Checks if the string builder contains the specified char.
	/// @param ch  the character to find
	/// @return true if the builder contains the character
	pub fn contains(&self, ch: u16) -> bool {
		/* final */ let this_buf: [char; _] = self.buffer;
		for i in 0..self.size {
			if this_buf[i] == ch {
				return true;
			}
		}
		return false;
	}

	/// Checks if the string builder contains the specified string.
	/// @param str  the string to find
	/// @return true if the builder contains the string
	pub fn contains(&self, str: &java::lang::String) -> bool {
		return self.index_of(str, 0) >= 0;
	}

	/// Checks if the string builder contains a string matched using the
	/// specified matcher.
	/// <p>
	/// Matchers can be used to perform advanced searching behavior.
	/// For example you could write a matcher to search for the character
	/// 'a' followed by a number.
	/// </p>
	/// @param matcher  the matcher to use, null returns -1
	/// @return true if the matcher finds a match in the builder
	pub fn contains(&self, matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> bool {
		return self.index_of(matcher, 0) >= 0;
	}

	/// Deletes the characters between the two specified indices.
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param endIndex  the end index, exclusive, must be valid except
	/// that if too large it is treated as end of string
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn delete(&mut self, start_index: i32, mut end_index: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		end_index = self.validate_range(start_index, end_index)?;
		/* final */ let len: i32 = end_index - start_index;
		if len > 0 {
			self.delete_impl(start_index, end_index, len);
		}
		return self;
	}

	/// Deletes the character wherever it occurs in the builder.
	/// @param ch  the character to delete
	/// @return this, to enable chaining
	pub fn delete_all(&mut self, ch: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		for i in 0..self.size {
			if self.buffer[i] == ch {
				/* final */ let start: i32 = i;
				while { i += 1; i } < self.size {
					if self.buffer[i] != ch {
						break;
					}
				}
				/* final */ let len: i32 = i - start;
				self.delete_impl(start, i, len);
				i -= len;
			}
		}
		return self;
	}

	/// Deletes the string wherever it occurs in the builder.
	/// @param str  the string to delete, null causes no action
	/// @return this, to enable chaining
	pub fn delete_all(&mut self, str: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		/* final */ let len: i32 = StringUtils::length(str);
		if len > 0 {
			let mut index: i32 = self.index_of(str, 0);
			while index >= 0 {
				self.delete_impl(index, index + len, len);
				index = self.index_of(str, index);
			}
		}
		return self;
	}

	/// Deletes all parts of the builder that the matcher matches.
	/// <p>
	/// Matchers can be used to perform advanced deletion behavior.
	/// For example you could write a matcher to delete all occurrences
	/// where the character 'a' is followed by a number.
	/// </p>
	/// @param matcher  the matcher to use to find the deletion, null causes no action
	/// @return this, to enable chaining
	pub fn delete_all(&mut self, matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.replace(matcher, null, 0, self.size, -1);
	}

	/// Deletes the character at the specified index.
	/// @see #charAt(int)
	/// @see #setCharAt(int, char)
	/// @param index  the index to delete
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn delete_char_at(&mut self, index: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if index < 0 || index >= self.size {
			return Err(StringIndexOutOfBoundsException::new(index));
		}
		self.delete_impl(index, index + 1, 1);
		return self;
	}

	/// Deletes the character wherever it occurs in the builder.
	/// @param ch  the character to delete
	/// @return this, to enable chaining
	pub fn delete_first(&mut self, ch: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		for i in 0..self.size {
			if self.buffer[i] == ch {
				self.delete_impl(i, i + 1, 1);
				break;
			}
		}
		return self;
	}

	/// Deletes the string wherever it occurs in the builder.
	/// @param str  the string to delete, null causes no action
	/// @return this, to enable chaining
	pub fn delete_first(&mut self, str: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		/* final */ let len: i32 = StringUtils::length(str);
		if len > 0 {
			/* final */ let index: i32 = self.index_of(str, 0);
			if index >= 0 {
				self.delete_impl(index, index + len, len);
			}
		}
		return self;
	}

	/// Deletes the first match within the builder using the specified matcher.
	/// <p>
	/// Matchers can be used to perform advanced deletion behavior.
	/// For example you could write a matcher to delete
	/// where the character 'a' is followed by a number.
	/// </p>
	/// @param matcher  the matcher to use to find the deletion, null causes no action
	/// @return this, to enable chaining
	pub fn delete_first(&mut self, matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.replace(matcher, null, 0, self.size, 1);
	}

	/// Internal method to delete a range without validation.
	/// @param startIndex  the start index, must be valid
	/// @param endIndex  the end index (exclusive), must be valid
	/// @param len  the length, must be valid
	/// @throws IndexOutOfBoundsException if any index is invalid
	fn delete_impl(&mut self, start_index: i32, end_index: i32, len: i32) {
		System::arraycopy(self.buffer, end_index, self.buffer, start_index, self.size - end_index);
		self.size -= len;
	}

	/// Checks whether this builder ends with the specified string.
	/// <p>
	/// Note that this method handles null input quietly, unlike String.
	/// </p>
	/// @param str  the string to search for, null returns false
	/// @return true if the builder ends with the string
	pub fn ends_with(&self, str: &java::lang::String) -> bool {
		if str == null {
			return false;
		}
		/* final */ let len: i32 = str.length();
		if len == 0 {
			return true;
		}
		if len > self.size {
			return false;
		}
		let mut pos: i32 = self.size - len;
		{
			let mut i: i32 = 0;
			while i < len {
				if self.buffer[pos] != str.charAt(i) {
					return false;
				}
				i += 1;
				pos += 1;
			}
		}
		return true;
	}

	/// Checks the capacity and ensures that it is at least the size specified.
	/// @param capacity  the capacity to ensure
	/// @return this, to enable chaining
	pub fn ensure_capacity(&mut self, capacity: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if capacity > self.buffer.length {
			self.buffer = ArrayUtils::arraycopy(self.buffer, 0, 0, self.size, || [None; capacity * 2]);
		}
		return self;
	}

	/// Checks the contents of this builder against another to see if they
	/// contain the same character content.
	/// @param obj  the object to check, null returns false
	/// @return true if the builders contain the same characters in the same order
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		return java::lang::instance_of::<StrBuilder>(obj) && self.equals(obj as StrBuilder);
	}

	/// Checks the contents of this builder against another to see if they
	/// contain the same character content.
	/// @param other  the object to check, null returns false
	/// @return true if the builders contain the same characters in the same order
	pub fn equals(&self, other: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder) -> bool {
		if self == other {
			return true;
		}
		if other == null {
			return false;
		}
		if self.size != other.size {
			return false;
		}
		/* final */ let this_buf: [char; _] = self.buffer;
		/* final */ let other_buf: [char; _] = other.buffer;
		{
			let mut i: i32 = self.size - 1;
			while i >= 0 {
				if this_buf[i] != other_buf[i] {
					return false;
				}
				i -= 1;
			}
		}
		return true;
	}

	/// Checks the contents of this builder against another to see if they
	/// contain the same character content ignoring case.
	/// @param other  the object to check, null returns false
	/// @return true if the builders contain the same characters in the same order
	pub fn equals_ignore_case(&self, other: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder) -> bool {
		if self == other {
			return true;
		}
		if self.size != other.size {
			return false;
		}
		/* final */ let this_buf: [char; _] = self.buffer;
		/* final */ let other_buf: [char; _] = other.buffer;
		{
			let mut i: i32 = self.size - 1;
			while i >= 0 {
				/* final */ let c1: char = this_buf[i];
				/* final */ let c2: char = other_buf[i];
				if c1 != c2 && Character::toUpperCase(c1) != Character::toUpperCase(c2) {
					return false;
				}
				i -= 1;
			}
		}
		return true;
	}

	/// Copies the character array into the specified array.
	/// @param destination  the destination array, null will cause an array to be created
	/// @return the input array, unless that was null or too small
	pub fn get_chars(&self, destination: &mut [u16]) -> &[u16] {
		/* final */ let len: i32 = self.length();
		if destination == null || destination.length < len {
			destination = [None; len];
		}
		return ArrayUtils::arraycopy(self.buffer, 0, destination, 0, len);
	}

	/// Copies the character array into the specified array.
	/// @param startIndex  first index to copy, inclusive, must be valid
	/// @param endIndex  last index, exclusive, must be valid
	/// @param destination  the destination array, must not be null or too small
	/// @param destinationIndex  the index to start copying in destination
	/// @throws NullPointerException if the array is null
	/// @throws IndexOutOfBoundsException if any index is invalid
	pub fn get_chars(&self, start_index: i32, end_index: i32, destination: &[u16], destination_index: i32) /* thrown(java.lang.StringIndexOutOfBoundsException) */ {
		if start_index < 0 {
			return Err(StringIndexOutOfBoundsException::new(start_index));
		}
		if end_index < 0 || end_index > self.length() {
			return Err(StringIndexOutOfBoundsException::new(end_index));
		}
		if start_index > end_index {
			return Err(StringIndexOutOfBoundsException::new("end < start"));
		}
		System::arraycopy(self.buffer, start_index, destination, destination_index, end_index - start_index);
	}

	/// Gets the text to be appended when a {@link #appendNewLine() new line} is added.
	/// @return The new line text, {@code null} means use the system default from {@link System#lineSeparator()}.
	pub fn get_new_line_text(&self) -> java::lang::String {
		return self.new_line;
	}

	/// Gets the text to be appended when null is added.
	/// @return the null text, null means no append
	pub fn get_null_text(&self) -> java::lang::String {
		return self.null_text;
	}

	/// Gets a suitable hash code for this builder.
	/// @return a hash code
	pub fn hash_code(&self) -> i32 {
		/* final */ let buf: [char; _] = self.buffer;
		let mut hash: i32 = 0;
		{
			let mut i: i32 = self.size - 1;
			while i >= 0 {
				hash = 31 * hash + buf[i];
				i -= 1;
			}
		}
		return hash;
	}

	/// Searches the string builder to find the first reference to the specified char.
	/// @param ch  the character to find
	/// @return the first index of the character, or -1 if not found
	pub fn index_of(&self, ch: u16) -> i32 {
		return self.index_of(ch, 0);
	}

	/// Searches the string builder to find the first reference to the specified char.
	/// @param ch  the character to find
	/// @param startIndex  the index to start at, invalid index rounded to edge
	/// @return the first index of the character, or -1 if not found
	pub fn index_of(&self, ch: u16, mut start_index: i32) -> i32 {
		start_index = Math::max(start_index, 0);
		if start_index >= self.size {
			return -1;
		}
		/* final */ let this_buf: [char; _] = self.buffer;
		for i in start_index..self.size {
			if this_buf[i] == ch {
				return i;
			}
		}
		return -1;
	}

	/// Searches the string builder to find the first reference to the specified string.
	/// <p>
	/// Note that a null input string will return -1, whereas the JDK throws an exception.
	/// </p>
	/// @param str  the string to find, null returns -1
	/// @return the first index of the string, or -1 if not found
	pub fn index_of(&self, str: &java::lang::String) -> i32 {
		return self.index_of(str, 0);
	}

	/// Searches the string builder to find the first reference to the specified
	/// string starting searching from the given index.
	/// <p>
	/// Note that a null input string will return -1, whereas the JDK throws an exception.
	/// </p>
	/// @param str  the string to find, null returns -1
	/// @param startIndex  the index to start at, invalid index rounded to edge
	/// @return the first index of the string, or -1 if not found
	pub fn index_of(&self, str: &java::lang::String, start_index: i32) -> i32 {
		return crate::org::apache::commons::lang3::strings::CS.index_of(self, str, start_index);
	}

	/// Searches the string builder using the matcher to find the first match.
	/// <p>
	/// Matchers can be used to perform advanced searching behavior.
	/// For example you could write a matcher to find the character 'a'
	/// followed by a number.
	/// </p>
	/// @param matcher  the matcher to use, null returns -1
	/// @return the first index matched, or -1 if not found
	pub fn index_of(&self, matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> i32 {
		return self.index_of(matcher, 0);
	}

	/// Searches the string builder using the matcher to find the first
	/// match searching from the given index.
	/// <p>
	/// Matchers can be used to perform advanced searching behavior.
	/// For example you could write a matcher to find the character 'a'
	/// followed by a number.
	/// </p>
	/// @param matcher  the matcher to use, null returns -1
	/// @param startIndex  the index to start at, invalid index rounded to edge
	/// @return the first index matched, or -1 if not found
	pub fn index_of(&self, matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher, mut start_index: i32) -> i32 {
		start_index = Math::max(start_index, 0);
		if matcher == null || start_index >= self.size {
			return -1;
		}
		/* final */ let len: i32 = self.size;
		/* final */ let buf: [char; _] = self.buffer;
		for i in start_index..len {
			if matcher.is_match(buf, i, start_index, len) > 0 {
				return i;
			}
		}
		return -1;
	}

	/// Inserts the value into this builder.
	/// @param index  the index to add at, must be valid
	/// @param value  the value to insert
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn insert(&mut self, mut index: i32, value: bool) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		self.validate_index(index)?;
		if value {
			self.ensure_capacity(self.size + 4);
			System::arraycopy(self.buffer, index, self.buffer, index + 4, self.size - index);
			self.buffer[{ let index_ = index; index += 1; index_ }] = 't';
			self.buffer[{ let index_ = index; index += 1; index_ }] = 'r';
			self.buffer[{ let index_ = index; index += 1; index_ }] = 'u';
			self.buffer[index] = 'e';
			self.size += 4;
		} else {
			self.ensure_capacity(self.size + 5);
			System::arraycopy(self.buffer, index, self.buffer, index + 5, self.size - index);
			self.buffer[{ let index_ = index; index += 1; index_ }] = 'f';
			self.buffer[{ let index_ = index; index += 1; index_ }] = 'a';
			self.buffer[{ let index_ = index; index += 1; index_ }] = 'l';
			self.buffer[{ let index_ = index; index += 1; index_ }] = 's';
			self.buffer[index] = 'e';
			self.size += 5;
		}
		return self;
	}

	/// Inserts the value into this builder.
	/// @param index  the index to add at, must be valid
	/// @param value  the value to insert
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn insert(&mut self, mut index: i32, value: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		self.validate_index(index)?;
		self.ensure_capacity(self.size + 1);
		System::arraycopy(self.buffer, index, self.buffer, index + 1, self.size - index);
		self.buffer[index] = value;
		self.size += 1;
		return self;
	}

	/// Inserts the character array into this builder.
	/// Inserting null will use the stored null text value.
	/// @param index  the index to add at, must be valid
	/// @param chars  the char array to insert
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn insert(&mut self, index: i32, chars: &[u16]) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		self.validate_index(index)?;
		if chars == null {
			return self.insert(index, self.null_text);
		}
		/* final */ let len: i32 = chars.length;
		if len > 0 {
			self.ensure_capacity(self.size + len);
			System::arraycopy(self.buffer, index, self.buffer, index + len, self.size - index);
			System::arraycopy(chars, 0, self.buffer, index, len);
			self.size += len;
		}
		return self;
	}

	/// Inserts part of the character array into this builder.
	/// Inserting null will use the stored null text value.
	/// @param index  the index to add at, must be valid
	/// @param chars  the char array to insert
	/// @param offset  the offset into the character array to start at, must be valid
	/// @param length  the length of the character array part to copy, must be positive
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if any index is invalid
	pub fn insert(&mut self, index: i32, chars: &[u16], offset: i32, length: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		self.validate_index(index)?;
		if chars == null {
			return self.insert(index, self.null_text);
		}
		if offset < 0 || offset > chars.length {
			return Err(StringIndexOutOfBoundsException::new("Invalid offset: " + offset));
		}
		if length < 0 || offset + length > chars.length {
			return Err(StringIndexOutOfBoundsException::new("Invalid length: " + length));
		}
		if length > 0 {
			self.ensure_capacity(self.size + length);
			System::arraycopy(self.buffer, index, self.buffer, index + length, self.size - index);
			System::arraycopy(chars, offset, self.buffer, index, length);
			self.size += length;
		}
		return self;
	}

	/// Inserts the value into this builder.
	/// @param index  the index to add at, must be valid
	/// @param value  the value to insert
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn insert(&mut self, index: i32, value: f64) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.insert(index, &String::valueOf(value));
	}

	/// Inserts the value into this builder.
	/// @param index  the index to add at, must be valid
	/// @param value  the value to insert
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn insert(&mut self, index: i32, value: f32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.insert(index, &String::valueOf(value));
	}

	/// Inserts the value into this builder.
	/// @param index  the index to add at, must be valid
	/// @param value  the value to insert
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn insert(&mut self, index: i32, value: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.insert(index, &String::valueOf(value));
	}

	/// Inserts the value into this builder.
	/// @param index  the index to add at, must be valid
	/// @param value  the value to insert
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn insert(&mut self, index: i32, value: i64) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.insert(index, &String::valueOf(value));
	}

	/// Inserts the string representation of an object into this builder.
	/// Inserting null will use the stored null text value.
	/// @param index  the index to add at, must be valid
	/// @param obj  the object to insert
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn insert(&mut self, index: i32, obj: &java::lang::Object) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if obj == null {
			return self.insert(index, self.null_text);
		}
		return self.insert(index, &obj.toString());
	}

	/// Inserts the string into this builder.
	/// Inserting null will use the stored null text value.
	/// @param index  the index to add at, must be valid
	/// @param str  the string to insert
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn insert(&mut self, index: i32, str: &mut java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		self.validate_index(index)?;
		if str == null {
			str = self.null_text;
		}
		if str != null {
			/* final */ let str_len: i32 = str.length();
			if str_len > 0 {
				/* final */ let new_size: i32 = self.size + str_len;
				self.ensure_capacity(new_size);
				System::arraycopy(self.buffer, index, self.buffer, index + str_len, self.size - index);
				self.size = new_size;
				str.getChars(0, str_len, self.buffer, index);
			}
		}
		return self;
	}

	/// Checks is the string builder is empty (convenience Collections API style method).
	/// <p>
	/// This method is the same as checking {@link #length()} and is provided to match the
	/// API of Collections.
	/// </p>
	/// @return {@code true} if the size is {@code 0}.
	pub fn is_empty(&self) -> bool {
		return self.size == 0;
	}

	/// Checks is the string builder is not empty (convenience Collections API style method).
	/// <p>
	/// This method is the same as checking {@link #length()} and is provided to match the
	/// API of Collections.
	/// </p>
	/// @return {@code true} if the size is greater than {@code 0}.
	/// @since 3.12.0
	pub fn is_not_empty(&self) -> bool {
		return self.size > 0;
	}

	/// Searches the string builder to find the last reference to the specified char.
	/// @param ch  the character to find
	/// @return the last index of the character, or -1 if not found
	pub fn last_index_of(&self, ch: u16) -> i32 {
		return self.last_index_of(ch, self.size - 1);
	}

	/// Searches the string builder to find the last reference to the specified char.
	/// @param ch  the character to find
	/// @param startIndex  the index to start at, invalid index rounded to edge
	/// @return the last index of the character, or -1 if not found
	pub fn last_index_of(&self, ch: u16, mut start_index: i32) -> i32 {
		start_index = if start_index >= self.size { self.size - 1 } else { start_index };
		if start_index < 0 {
			return -1;
		}
		{
			let mut i: i32 = start_index;
			while i >= 0 {
				if self.buffer[i] == ch {
					return i;
				}
				i -= 1;
			}
		}
		return -1;
	}

	/// Searches the string builder to find the last reference to the specified string.
	/// <p>
	/// Note that a null input string will return -1, whereas the JDK throws an exception.
	/// </p>
	/// @param str  the string to find, null returns -1
	/// @return the last index of the string, or -1 if not found
	pub fn last_index_of(&self, str: &java::lang::String) -> i32 {
		return self.last_index_of(str, self.size - 1);
	}

	/// Searches the string builder to find the last reference to the specified
	/// string starting searching from the given index.
	/// <p>
	/// Note that a null input string will return -1, whereas the JDK throws an exception.
	/// </p>
	/// @param str  the string to find, null returns -1
	/// @param startIndex  the index to start at, invalid index rounded to edge
	/// @return the last index of the string, or -1 if not found
	pub fn last_index_of(&self, str: &java::lang::String, start_index: i32) -> i32 {
		return crate::org::apache::commons::lang3::strings::CS.last_index_of(self, str, start_index);
	}

	/// Searches the string builder using the matcher to find the last match.
	/// <p>
	/// Matchers can be used to perform advanced searching behavior.
	/// For example you could write a matcher to find the character 'a'
	/// followed by a number.
	/// </p>
	/// @param matcher  the matcher to use, null returns -1
	/// @return the last index matched, or -1 if not found
	pub fn last_index_of(&self, matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> i32 {
		return self.last_index_of(matcher, self.size);
	}

	/// Searches the string builder using the matcher to find the last
	/// match searching from the given index.
	/// <p>
	/// Matchers can be used to perform advanced searching behavior.
	/// For example you could write a matcher to find the character 'a'
	/// followed by a number.
	/// </p>
	/// @param matcher  the matcher to use, null returns -1
	/// @param startIndex  the index to start at, invalid index rounded to edge
	/// @return the last index matched, or -1 if not found
	pub fn last_index_of(&self, matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher, mut start_index: i32) -> i32 {
		start_index = if start_index >= self.size { self.size - 1 } else { start_index };
		if matcher == null || start_index < 0 {
			return -1;
		}
		/* final */ let buf: [char; _] = self.buffer;
		/* final */ let end_index: i32 = start_index + 1;
		{
			let mut i: i32 = start_index;
			while i >= 0 {
				if matcher.is_match(buf, i, 0, end_index) > 0 {
					return i;
				}
				i -= 1;
			}
		}
		return -1;
	}

	/// Extracts the leftmost characters from the string builder without
	/// throwing an exception.
	/// <p>
	/// This method extracts the left {@code length} characters from
	/// the builder. If this many characters are not available, the whole
	/// builder is returned. Thus the returned string may be shorter than the
	/// length requested.
	/// </p>
	/// @param length  the number of characters to extract, negative returns empty string
	/// @return the new string
	pub fn left_string(&self, length: i32) -> java::lang::String {
		if length <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		if length >= self.size {
			return String::new(self.buffer, 0, self.size);
		}
		return String::new(self.buffer, 0, length);
	}

	/// Gets the length of the string builder.
	/// @return the length
	pub fn length(&self) -> i32 {
		return self.size;
	}

	/// Extracts some characters from the middle of the string builder without
	/// throwing an exception.
	/// <p>
	/// This method extracts {@code length} characters from the builder
	/// at the specified index.
	/// If the index is negative it is treated as zero.
	/// If the index is greater than the builder size, it is treated as the builder size.
	/// If the length is negative, the empty string is returned.
	/// If insufficient characters are available in the builder, as much as possible is returned.
	/// Thus the returned string may be shorter than the length requested.
	/// </p>
	/// @param index  the index to start at, negative means zero
	/// @param length  the number of characters to extract, negative returns empty string
	/// @return the new string
	pub fn mid_string(&self, mut index: i32, length: i32) -> java::lang::String {
		if index < 0 {
			index = 0;
		}
		if length <= 0 || index >= self.size {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		if self.size <= index + length {
			return String::new(self.buffer, index, self.size - index);
		}
		return String::new(self.buffer, index, length);
	}

	/// Minimizes the capacity to the actual length of the string.
	/// @return this, to enable chaining
	pub fn minimize_capacity(&mut self) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if self.buffer.length > self.length() {
			self.buffer = ArrayUtils::arraycopy(self.buffer, 0, 0, self.size, || [None; self.length()]);
		}
		return self;
	}

	/// If possible, reads chars from the provided {@link Readable} directly into underlying
	/// character buffer without making extra copies.
	/// @param readable  object to read from
	/// @return the number of characters read
	/// @throws IOException if an I/O error occurs.
	/// @since 3.4
	/// @see #appendTo(Appendable)
	pub fn read_from(&mut self, readable: &java::lang::Readable) -> i32 {
		/* final */ let old_size: i32 = self.size;
		if java::lang::instance_of::<Reader>(readable) {
			/* final */ let r: Reader = readable as Reader;
			self.ensure_capacity(self.size + 1);
			let mut read: i32;
			while (read = r.read(self.buffer, self.size, self.buffer.length - self.size)) != -1 {
				self.size += read;
				self.ensure_capacity(self.size + 1);
			}
		} else if java::lang::instance_of::<CharBuffer>(readable) {
			/* final */ let cb: CharBuffer = readable as CharBuffer;
			/* final */ let remaining: i32 = cb.remaining();
			self.ensure_capacity(self.size + remaining);
			cb.get(self.buffer, self.size, remaining);
			self.size += remaining;
		} else {
			while true {
				self.ensure_capacity(self.size + 1);
				/* final */ let buf: CharBuffer = CharBuffer::wrap(self.buffer, self.size, self.buffer.length - self.size);
				/* final */ let read: i32 = readable.read(buf);
				if read == -1 {
					break;
				}
				self.size += read;
			}
		}
		return self.size - old_size;
	}

	/// Replaces a portion of the string builder with another string.
	/// The length of the inserted string does not have to match the removed length.
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param endIndex  the end index, exclusive, must be valid except
	/// that if too large it is treated as end of string
	/// @param replaceStr  the string to replace with, null means delete range
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn replace(&mut self, start_index: i32, mut end_index: i32, replace_str: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		end_index = self.validate_range(start_index, end_index)?;
		/* final */ let insert_len: i32 = StringUtils::length(replace_str);
		self.replace_impl(start_index, end_index, end_index - start_index, replace_str, insert_len);
		return self;
	}

	/// Advanced search and replaces within the builder using a matcher.
	/// <p>
	/// Matchers can be used to perform advanced behavior.
	/// For example you could write a matcher to delete all occurrences
	/// where the character 'a' is followed by a number.
	/// </p>
	/// @param matcher  the matcher to use to find the deletion, null causes no action
	/// @param replaceStr  the string to replace the match with, null is a delete
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param endIndex  the end index, exclusive, must be valid except
	/// that if too large it is treated as end of string
	/// @param replaceCount  the number of times to replace, -1 for replace all
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if start index is invalid
	pub fn replace(&mut self, matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher, replace_str: &java::lang::String, start_index: i32, mut end_index: i32, replace_count: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		end_index = self.validate_range(start_index, end_index)?;
		return self.replace_impl(matcher, replace_str, start_index, end_index, replace_count);
	}

	/// Replaces the search character with the replace character
	/// throughout the builder.
	/// @param search  the search character
	/// @param replace  the replace character
	/// @return this, to enable chaining
	pub fn replace_all(&mut self, search: u16, replace: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if search != replace {
			for i in 0..self.size {
				if self.buffer[i] == search {
					self.buffer[i] = replace;
				}
			}
		}
		return self;
	}

	/// Replaces the search string with the replace string throughout the builder.
	/// @param searchStr  the search string, null causes no action to occur
	/// @param replaceStr  the replace string, null is equivalent to an empty string
	/// @return this, to enable chaining
	pub fn replace_all(&mut self, search_str: &java::lang::String, replace_str: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		/* final */ let search_len: i32 = StringUtils::length(search_str);
		if search_len > 0 {
			/* final */ let replace_len: i32 = StringUtils::length(replace_str);
			let mut index: i32 = self.index_of(search_str, 0);
			while index >= 0 {
				self.replace_impl(index, index + search_len, search_len, replace_str, replace_len);
				index = self.index_of(search_str, index + replace_len);
			}
		}
		return self;
	}

	/// Replaces all matches within the builder with the replace string.
	/// <p>
	/// Matchers can be used to perform advanced replace behavior.
	/// For example you could write a matcher to replace all occurrences
	/// where the character 'a' is followed by a number.
	/// </p>
	/// @param matcher  the matcher to use to find the deletion, null causes no action
	/// @param replaceStr  the replace string, null is equivalent to an empty string
	/// @return this, to enable chaining
	pub fn replace_all(&mut self, matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher, replace_str: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.replace(matcher, replace_str, 0, self.size, -1)?;
	}

	/// Replaces the first instance of the search character with the
	/// replace character in the builder.
	/// @param search  the search character
	/// @param replace  the replace character
	/// @return this, to enable chaining
	pub fn replace_first(&mut self, search: u16, replace: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if search != replace {
			for i in 0..self.size {
				if self.buffer[i] == search {
					self.buffer[i] = replace;
					break;
				}
			}
		}
		return self;
	}

	/// Replaces the first instance of the search string with the replace string.
	/// @param searchStr  the search string, null causes no action to occur
	/// @param replaceStr  the replace string, null is equivalent to an empty string
	/// @return this, to enable chaining
	pub fn replace_first(&mut self, search_str: &java::lang::String, replace_str: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		/* final */ let search_len: i32 = StringUtils::length(search_str);
		if search_len > 0 {
			/* final */ let index: i32 = self.index_of(search_str, 0);
			if index >= 0 {
				/* final */ let replace_len: i32 = StringUtils::length(replace_str);
				self.replace_impl(index, index + search_len, search_len, replace_str, replace_len);
			}
		}
		return self;
	}

	/// Replaces the first match within the builder with the replace string.
	/// <p>
	/// Matchers can be used to perform advanced replace behavior.
	/// For example you could write a matcher to replace
	/// where the character 'a' is followed by a number.
	/// </p>
	/// @param matcher  the matcher to use to find the deletion, null causes no action
	/// @param replaceStr  the replace string, null is equivalent to an empty string
	/// @return this, to enable chaining
	pub fn replace_first(&mut self, matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher, replace_str: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		return self.replace(matcher, replace_str, 0, self.size, 1)?;
	}

	/// Internal method to delete a range without validation.
	/// @param startIndex  the start index, must be valid
	/// @param endIndex  the end index (exclusive), must be valid
	/// @param removeLen  the length to remove (endIndex - startIndex), must be valid
	/// @param insertStr  the string to replace with, null means delete range
	/// @param insertLen  the length of the insert string, must be valid
	/// @throws IndexOutOfBoundsException if any index is invalid
	fn replace_impl(&mut self, start_index: i32, end_index: i32, remove_len: i32, insert_str: &java::lang::String, insert_len: i32) {
		/* final */ let new_size: i32 = self.size - remove_len + insert_len;
		if insert_len != remove_len {
			self.ensure_capacity(new_size);
			System::arraycopy(self.buffer, end_index, self.buffer, start_index + insert_len, self.size - end_index);
			self.size = new_size;
		}
		if insert_len > 0 {
			insert_str.getChars(0, insert_len, self.buffer, start_index);
		}
	}

	/// Replaces within the builder using a matcher.
	/// <p>
	/// Matchers can be used to perform advanced behavior.
	/// For example you could write a matcher to delete all occurrences
	/// where the character 'a' is followed by a number.
	/// </p>
	/// @param matcher  the matcher to use to find the deletion, null causes no action
	/// @param replaceStr  the string to replace the match with, null is a delete
	/// @param from  the start index, must be valid
	/// @param to  the end index (exclusive), must be valid
	/// @param replaceCount  the number of times to replace, -1 for replace all
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if any index is invalid
	fn replace_impl(&mut self, matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher, replace_str: &java::lang::String, from: i32, mut to: i32, mut replace_count: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if matcher == null || self.size == 0 {
			return self;
		}
		/* final */ let replace_len: i32 = StringUtils::length(replace_str);
		{
			let mut i: i32 = from;
			while i < to && replace_count != 0 {
				/* final */ let buf: [char; _] = self.buffer;
				/* final */ let remove_len: i32 = matcher.is_match(buf, i, from, to);
				if remove_len > 0 {
					self.replace_impl(i, i + remove_len, remove_len, replace_str, replace_len);
					to = to - remove_len + replace_len;
					i = i + replace_len - 1;
					if replace_count > 0 {
						replace_count -= 1;
					}
				}
				i += 1;
			}
		}
		return self;
	}

	/// Reverses the string builder placing each character in the opposite index.
	/// @return this, to enable chaining
	pub fn reverse(&self) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if self.size == 0 {
			return self;
		}
		/* final */ let half: i32 = self.size / 2;
		/* final */ let buf: [char; _] = self.buffer;
		{
			let mut left_idx: i32 = 0;
			let mut right_idx: i32 = self.size - 1;
			while left_idx < half {
				/* final */ let swap: char = buf[left_idx];
				buf[left_idx] = buf[right_idx];
				buf[right_idx] = swap;
				left_idx += 1;
				right_idx -= 1;
			}
		}
		return self;
	}

	/// Extracts the rightmost characters from the string builder without
	/// throwing an exception.
	/// <p>
	/// This method extracts the right {@code length} characters from
	/// the builder. If this many characters are not available, the whole
	/// builder is returned. Thus the returned string may be shorter than the
	/// length requested.
	/// </p>
	/// @param length  the number of characters to extract, negative returns empty string
	/// @return the new string
	pub fn right_string(&self, length: i32) -> java::lang::String {
		if length <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		if length >= self.size {
			return String::new(self.buffer, 0, self.size);
		}
		return String::new(self.buffer, self.size - length, length);
	}

	/// Sets the character at the specified index.
	/// @see #charAt(int)
	/// @see #deleteCharAt(int)
	/// @param index  the index to set
	/// @param ch  the new character
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn set_char_at(&mut self, mut index: i32, ch: u16) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if index < 0 || index >= self.length() {
			return Err(StringIndexOutOfBoundsException::new(index));
		}
		self.buffer[index] = ch;
		return self;
	}

	/// Updates the length of the builder by either dropping the last characters
	/// or adding filler of Unicode zero.
	/// @param length  the length to set to, must be zero or positive
	/// @return this, to enable chaining
	/// @throws IndexOutOfBoundsException if the length is negative
	pub fn set_length(&mut self, length: i32) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if length < 0 {
			return Err(StringIndexOutOfBoundsException::new(length));
		}
		if length < self.size {
			self.size = length;
		} else if length > self.size {
			self.ensure_capacity(length);
			Arrays::fill(self.buffer, self.size, length, crate::org::apache::commons::lang3::char_utils::CharUtils::NUL);
			self.size = length;
		}
		return self;
	}

	/// Sets the text to be appended when {@link #appendNewLine() new line} is called.
	/// @param newLine the new line text, {@code null} means use the system default from {@link System#lineSeparator()}.
	/// @return {@code this} instance.
	pub fn set_new_line_text(&mut self, new_line: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		self.newLine = new_line;
		return self;
	}

	/// Sets the text to be appended when null is added.
	/// @param nullText  the null text, null means no append
	/// @return this, to enable chaining
	pub fn set_null_text(&mut self, null_text: &mut java::lang::String) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if StringUtils::is_empty(null_text) {
			null_text = null;
		}
		self.nullText = null_text;
		return self;
	}

	/// Gets the length of the string builder.
	/// <p>
	/// This method is the same as {@link #length()} and is provided to match the
	/// API of Collections.
	/// </p>
	/// @return the length
	pub fn size(&self) -> i32 {
		return self.size;
	}

	/// Checks whether this builder starts with the specified string.
	/// <p>
	/// Note that this method handles null input quietly, unlike String.
	/// </p>
	/// @param str  the string to search for, null returns false
	/// @return true if the builder starts with the string
	pub fn starts_with(&self, str: &java::lang::String) -> bool {
		if str == null {
			return false;
		}
		/* final */ let len: i32 = str.length();
		if len == 0 {
			return true;
		}
		if len > self.size {
			return false;
		}
		for i in 0..len {
			if self.buffer[i] != str.charAt(i) {
				return false;
			}
		}
		return true;
	}

	/// {@inheritDoc}
	/// @since 3.0
	pub fn sub_sequence(&self, start_index: i32, end_index: i32) -> java::lang::CharSequence {
		if start_index < 0 {
			return Err(StringIndexOutOfBoundsException::new(start_index));
		}
		if end_index > self.size {
			return Err(StringIndexOutOfBoundsException::new(end_index));
		}
		if start_index > end_index {
			return Err(StringIndexOutOfBoundsException::new(end_index - start_index));
		}
		return self.substring(start_index, end_index);
	}

	/// Extracts a portion of this string builder as a string.
	/// @param start  the start index, inclusive, must be valid
	/// @return the new string
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn substring(&self, start: i32) -> java::lang::String {
		return self.substring(start, self.size);
	}

	/// Extracts a portion of this string builder as a string.
	/// <p>
	/// Note: This method treats an endIndex greater than the length of the
	/// builder as equal to the length of the builder, and continues
	/// without error, unlike StringBuffer or String.
	/// </p>
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param endIndex  the end index, exclusive, must be valid except
	/// that if too large it is treated as end of string
	/// @return the new string
	/// @throws IndexOutOfBoundsException if the index is invalid
	pub fn substring(&self, start_index: i32, mut end_index: i32) -> java::lang::String {
		end_index = self.validate_range(start_index, end_index)?;
		return String::new(self.buffer, start_index, end_index - start_index);
	}

	/// Copies the builder's character array into a new character array.
	/// @return a new array that represents the contents of the builder
	pub fn to_char_array(&self) -> &[u16] {
		if self.size == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_CHAR_ARRAY;
		}
		return ArrayUtils::arraycopy(self.buffer, 0, 0, self.size, [char; _]::new);
	}

	/// Copies part of the builder's character array into a new character array.
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param endIndex  the end index, exclusive, must be valid except that
	/// if too large it is treated as end of string
	/// @return a new array that holds part of the contents of the builder
	/// @throws IndexOutOfBoundsException if startIndex is invalid,
	/// or if endIndex is invalid (but endIndex greater than size is valid)
	pub fn to_char_array(&self, start_index: i32, mut end_index: i32) -> &[u16] {
		end_index = self.validate_range(start_index, end_index)?;
		/* final */ let len: i32 = end_index - start_index;
		if len == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_CHAR_ARRAY;
		}
		return ArrayUtils::arraycopy(self.buffer, start_index, 0, len, [char; _]::new);
	}

	/// Gets a String version of the string builder, creating a new instance
	/// each time the method is called.
	/// <p>
	/// Note that unlike StringBuffer, the string version returned is
	/// independent of the string builder.
	/// </p>
	/// @return the builder as a String
	pub fn to_string(&self) -> java::lang::String {
		return String::new(self.buffer, 0, self.size);
	}

	/// Gets a StringBuffer version of the string builder, creating a
	/// new instance each time the method is called.
	/// @return the builder as a StringBuffer
	pub fn to_string_buffer(&self) -> java::lang::StringBuffer {
		return StringBuffer::new(self.size).append(self.buffer, 0, self.size);
	}

	/// Gets a StringBuilder version of the string builder, creating a
	/// new instance each time the method is called.
	/// @return the builder as a StringBuilder
	/// @since 3.2
	pub fn to_string_builder(&self) -> java::lang::StringBuilder {
		return StringBuilder::new(self.size).append(self.buffer, 0, self.size);
	}

	/// Trims the builder by removing characters less than or equal to a space
	/// from the beginning and end.
	/// @return this, to enable chaining
	pub fn trim(&mut self) -> crate::org::apache::commons::lang3::text::str_builder::StrBuilder {
		if self.size == 0 {
			return self;
		}
		let mut len: i32 = self.size;
		/* final */ let buf: [char; _] = self.buffer;
		let mut pos: i32 = 0;
		while pos < len && buf[pos] <= ' ' {
			pos += 1;
		}
		while pos < len && buf[len - 1] <= ' ' {
			len -= 1;
		}
		if len < self.size {
			self.delete(len, self.size)?;
		}
		if pos > 0 {
			self.delete(0, pos)?;
		}
		return self;
	}

	/// Validates parameters defining a single index in the builder.
	/// @param index  the index, must be valid
	/// @throws IndexOutOfBoundsException if the index is invalid
	fn validate_index(&self, index: i32) /* thrown(java.lang.StringIndexOutOfBoundsException) */ {
		if index < 0 || index > self.size {
			return Err(StringIndexOutOfBoundsException::new(index));
		}
	}

	/// Validates parameters defining a range of the builder.
	/// @param startIndex  the start index, inclusive, must be valid
	/// @param endIndex  the end index, exclusive, must be valid except
	/// that if too large it is treated as end of string
	/// @return the new string
	/// @throws IndexOutOfBoundsException if the index is invalid
	fn validate_range(&self, start_index: i32, mut end_index: i32) -> i32 {
		if start_index < 0 {
			return Err(StringIndexOutOfBoundsException::new(start_index));
		}
		if end_index > self.size {
			end_index = self.size;
		}
		if start_index > end_index {
			return Err(StringIndexOutOfBoundsException::new("end < start"));
		}
		return end_index;
	}
}

impl java::lang::CharSequence for StrBuilder {}

impl java::lang::Appendable for StrBuilder {}

impl java::io::Serializable for StrBuilder {}

impl crate::org::apache::commons::lang3::builder::builder::Builder for StrBuilder {}

/// Inner class to allow StrBuilder to operate as a reader.
struct StrBuilderReader {
	base: java::io::Reader,
	pos: i32,
	mark: i32,
}

impl StrBuilderReader {
	fn new() -> crate::org::apache::commons::lang3::text::str_builder::StrBuilderReader {
		let mut self_ = StrBuilderReader {
			base: java::io::Reader::new(),
			pos: 0,
			mark: 0,
		};
		self_
	}

	/// {@inheritDoc}
	pub fn close(&self) {// do nothing
	}

	/// {@inheritDoc}
	pub fn mark(&mut self, read_ahead_limit: i32) {
		self.mark = self.pos;
	}

	/// {@inheritDoc}
	pub fn mark_supported(&self) -> bool {
		return true;
	}

	/// {@inheritDoc}
	pub fn read(&mut self) -> i32 {
		if !self.ready() {
			return -1;
		}
		return self.char_at({ let pos_ = self.pos; self.pos += 1; pos_ })?;
	}

	/// {@inheritDoc}
	pub fn read(&mut self, b: &[u16], off: i32, mut len: i32) -> i32 {
		if off < 0 || len < 0 || off > b.length || off + len > b.length || off + len < 0 {
			return Err(IndexOutOfBoundsException::new());
		}
		if len == 0 {
			return 0;
		}
		if self.pos >= self.size() {
			return -1;
		}
		if self.pos + len > self.size() {
			len = self.size() - self.pos;
		}
		StrBuilder.get_chars(self.pos, self.pos + len, b, off)?;
		self.pos += len;
		return len;
	}

	/// {@inheritDoc}
	pub fn ready(&self) -> bool {
		return self.pos < self.size();
	}

	/// {@inheritDoc}
	pub fn reset(&mut self) {
		self.pos = self.mark;
	}

	/// {@inheritDoc}
	pub fn skip(&mut self, mut n: i64) -> i64 {
		if self.pos + n > self.size() {
			n = self.size() - self.pos;
		}
		if n < 0 {
			return 0;
		}
		self.pos = Math::addExact(self.pos, &Math::toIntExact(n));
		return n;
	}
}

impl java::lang::Readable for StrBuilderReader {}

impl java::io::Closeable for StrBuilderReader {}

impl java::lang::AutoCloseable for StrBuilderReader {}

/// Inner class to allow StrBuilder to operate as a tokenizer.
struct StrBuilderTokenizer {
	base: crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer,
}

impl StrBuilderTokenizer {
	fn new() -> crate::org::apache::commons::lang3::text::str_builder::StrBuilderTokenizer {
		let mut self_ = StrBuilderTokenizer {
			base: crate::org::apache::commons::lang3::text::str_tokenizer::StrTokenizer::new(),
		};
		self_
	}

	/// {@inheritDoc}
	pub fn get_content(&self) -> java::lang::String {
		/* final */ let str: String = self.base.get_content();
		if str == null {
			return StrBuilder.to_string();
		}
		return str;
	}

	/// {@inheritDoc}
	fn tokenize(&self, chars: &[u16], offset: i32, count: i32) -> java::util::List {
		if chars == null {
			return self.base.tokenize(StrBuilder.buffer, 0, &StrBuilder.size());
		}
		return self.base.tokenize(chars, offset, count);
	}
}

impl java::util::ListIterator for StrBuilderTokenizer {}

impl java::util::Iterator for StrBuilderTokenizer {}

impl java::lang::Cloneable for StrBuilderTokenizer {}

/// Inner class to allow StrBuilder to operate as a writer.
struct StrBuilderWriter {
	base: java::io::Writer,
}

impl StrBuilderWriter {
	fn new() -> crate::org::apache::commons::lang3::text::str_builder::StrBuilderWriter {
		let mut self_ = StrBuilderWriter {
			base: java::io::Writer::new(),
		};
		self_
	}

	/// {@inheritDoc}
	pub fn close(&self) {// do nothing
	}

	/// {@inheritDoc}
	pub fn flush(&self) {// do nothing
	}

	/// {@inheritDoc}
	pub fn write(&mut self, cbuf: &[u16]) {
		StrBuilder.append(cbuf);
	}

	/// {@inheritDoc}
	pub fn write(&mut self, cbuf: &[u16], off: i32, len: i32) /* thrown(java.lang.StringIndexOutOfBoundsException) */ {
		StrBuilder.append(cbuf, off, len)?;
	}

	/// {@inheritDoc}
	pub fn write(&mut self, c: i32) {
		StrBuilder.append(c as char);
	}

	/// {@inheritDoc}
	pub fn write(&mut self, str: &java::lang::String) {
		StrBuilder.append(str);
	}

	/// {@inheritDoc}
	pub fn write(&mut self, str: &java::lang::String, off: i32, len: i32) /* thrown(java.lang.StringIndexOutOfBoundsException) */ {
		StrBuilder.append(str, off, len)?;
	}
}

impl java::lang::Appendable for StrBuilderWriter {}

impl java::io::Closeable for StrBuilderWriter {}

impl java::lang::AutoCloseable for StrBuilderWriter {}

impl java::io::Flushable for StrBuilderWriter {}