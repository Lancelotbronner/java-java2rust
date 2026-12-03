use java::util::Formattable;
use java::util::FormattableFlags;
use java::util::Formatter;
use crate::org::apache::commons::lang3::object_utils::ObjectUtils;
use crate::org::apache::commons::lang3::string_utils::StringUtils;
use crate::org::apache::commons::lang3::validate::Validate;

/// Provides utilities for working with the {@link Formattable} interface.
/// <p>The {@link Formattable} interface provides basic control over formatting
/// when using a {@link Formatter}. It is primarily concerned with numeric precision
/// and padding, and is not designed to allow generalized alternate formats.</p>
/// @since 3.0
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/FormattableUtils.html">
/// FormattableUtils</a>.
pub struct FormattableUtils;

impl FormattableUtils {
	const SIMPLEST_FORMAT: java::lang::String = "%s";

	/// Handles the common {@link Formattable} operations of truncate-pad-append,
	/// with no ellipsis on precision overflow, and padding width underflow with
	/// spaces.
	/// @param seq  the string to handle, not null.
	/// @param formatter  the destination formatter, not null.
	/// @param flags  the flags for formatting, see {@link Formattable}.
	/// @param width  the width of the output, see {@link Formattable}.
	/// @param precision  the precision of the output, see {@link Formattable}.
	/// @return the {@code formatter} instance, not null.
	pub fn append(seq: &java::lang::CharSequence, formatter: &java::util::Formatter, flags: i32, width: i32, precision: i32) -> java::util::Formatter {
		return crate::org::apache::commons::lang3::text::formattable_utils::FormattableUtils::append(seq, formatter, flags, width, precision, ' ', null);
	}

	/// Handles the common {@link Formattable} operations of truncate-pad-append,
	/// with no ellipsis on precision overflow.
	/// @param seq  the string to handle, not null.
	/// @param formatter  the destination formatter, not null.
	/// @param flags  the flags for formatting, see {@link Formattable}.
	/// @param width  the width of the output, see {@link Formattable}.
	/// @param precision  the precision of the output, see {@link Formattable}.
	/// @param padChar  the pad character to use.
	/// @return the {@code formatter} instance, not null.
	pub fn append(seq: &java::lang::CharSequence, formatter: &java::util::Formatter, flags: i32, width: i32, precision: i32, pad_char: u16) -> java::util::Formatter {
		return crate::org::apache::commons::lang3::text::formattable_utils::FormattableUtils::append(seq, formatter, flags, width, precision, pad_char, null);
	}

	/// Handles the common {@link Formattable} operations of truncate-pad-append.
	/// @param seq  the string to handle, not null.
	/// @param formatter  the destination formatter, not null.
	/// @param flags  the flags for formatting, see {@link Formattable}.
	/// @param width  the width of the output, see {@link Formattable}.
	/// @param precision  the precision of the output, see {@link Formattable}.
	/// @param padChar  the pad character to use.
	/// @param ellipsis  the ellipsis to use when precision dictates truncation, null or
	/// empty causes a hard truncation.
	/// @return the {@code formatter} instance, not null.
	pub fn append(seq: &java::lang::CharSequence, formatter: &java::util::Formatter, flags: i32, width: i32, precision: i32, pad_char: u16, ellipsis: &java::lang::CharSequence) -> java::util::Formatter {
		Validate::is_true(ellipsis == null || precision < 0 || ellipsis.length() <= precision, "Specified ellipsis '%1$s' exceeds precision of %2$s", ellipsis, &Integer::valueOf(precision))?;
		/* final */ let buf: StringBuilder = StringBuilder::new(seq);
		if precision >= 0 && precision < seq.length() {
			/* final */ let actual_ellipsis: CharSequence = ObjectUtils::get_if_null(ellipsis, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
			buf.replace(precision - actual_ellipsis.length(), &seq.length(), &actual_ellipsis.toString());
		}
		/* final */ let left_justify: bool = (flags & FormattableFlags::LEFT_JUSTIFY) == FormattableFlags::LEFT_JUSTIFY;
		for i in buf.length()..width {
			buf.insert(if left_justify { i } else { 0 }, pad_char);
		}
		formatter.format(&buf.toString());
		return formatter;
	}

	/// Handles the common {@link Formattable} operations of truncate-pad-append,
	/// padding width underflow with spaces.
	/// @param seq  the string to handle, not null
	/// @param formatter  the destination formatter, not null.
	/// @param flags  the flags for formatting, see {@link Formattable}.
	/// @param width  the width of the output, see {@link Formattable}.
	/// @param precision  the precision of the output, see {@link Formattable}.
	/// @param ellipsis  the ellipsis to use when precision dictates truncation, null or
	/// empty causes a hard truncation.
	/// @return the {@code formatter} instance, not null.
	pub fn append(seq: &java::lang::CharSequence, formatter: &java::util::Formatter, flags: i32, width: i32, precision: i32, ellipsis: &java::lang::CharSequence) -> java::util::Formatter {
		return crate::org::apache::commons::lang3::text::formattable_utils::FormattableUtils::append(seq, formatter, flags, width, precision, ' ', ellipsis)?;
	}

	/// Gets the default formatted representation of the specified
	/// {@link Formattable}.
	/// @param formattable  the instance to convert to a string, not null.
	/// @return the resulting string, not null.
	pub fn to_string(formattable: &java::util::Formattable) -> java::lang::String {
		return String::format(crate::org::apache::commons::lang3::text::formattable_utils::FormattableUtils::SIMPLEST_FORMAT, formattable);
	}

	pub fn new() -> crate::org::apache::commons::lang3::text::formattable_utils::FormattableUtils {
		let mut self_ = FormattableUtils;
		self_
	}
}