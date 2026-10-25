use java::nio::charset::Charset;
use java::nio::charset::UnsupportedCharsetException;

/// Internal use only.
/// <p>
/// Provides utilities for {@link Charset}.
/// </p>
/// <p>
/// Package private since Apache Commons IO already provides a Charsets because {@link Charset} is in
/// {@code java.nio.charset}.
/// </p>
/// @since 3.10
struct Charsets;

impl Charsets {
	/// Returns the given {@code charset} or the default Charset if {@code charset} is null.
	/// @param charset a Charset or null.
	/// @return the given {@code charset} or the default Charset if {@code charset} is null.
	fn to_charset(charset: &/* Java */ java::nio::charset::Charset /**/) -> /* Java */ java::nio::charset::Charset /**/ {
		return if charset == null { Charset::defaultCharset() } else { charset };
	}

	/// Returns the given {@code charset} or the default Charset if {@code charset} is null.
	/// @param charsetName a Charset or null.
	/// @return the given {@code charset} or the default Charset if {@code charset} is null.
	/// @throws UnsupportedCharsetException If no support for the named charset is available in this instance of the Java
	/// virtual machine
	fn to_charset(charset_name: String) -> /* Java */ java::nio::charset::Charset /**/ {
		return if charset_name == null { Charset::defaultCharset() } else { Charset::forName(charset_name) };
	}

	/// Returns the given {@code charset} or the default Charset if {@code charset} is null.
	/// @param charsetName a Charset or null.
	/// @return the given {@code charset} or the default Charset if {@code charset} is null.
	fn to_charset_name(charset_name: String) -> String {
		return if charset_name == null { Charset::defaultCharset().name() } else { charset_name };
	}
}