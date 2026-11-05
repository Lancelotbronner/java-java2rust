use java::nio::charset::Charset;
use java::nio::charset::IllegalCharsetNameException;
use java::nio::charset::StandardCharsets;

/// Character encoding names required of every implementation of the Java platform.
/// <p>According to <a href="https://docs.oracle.com/javase/8/docs/api/java/nio/charset/Charset.html">JRE character
/// encoding names</a>:</p>
/// <p><cite>Every implementation of the Java platform is required to support the following character encodings.
/// Consult the release documentation for your implementation to see if any other encodings are supported.
/// </cite></p>
/// @see <a href="https://docs.oracle.com/javase/8/docs/technotes/guides/intl/encoding.doc.html">JRE character encoding names</a>
/// @since 2.1
/// @deprecated Java 7 introduced {@link java.nio.charset.StandardCharsets}, which defines these constants as
/// {@link Charset} objects. Use {@link Charset#name()} to get the string values provided in this class.
/// This class will be removed in a future release.
pub struct CharEncoding;

impl CharEncoding {
	/// Tests whether the named charset is supported.
	/// <p>This is similar to <a
	/// href="https://docs.oracle.com/javase/8/docs/api/java/nio/charset/Charset.html#isSupported%28java.lang.String%29">
	/// java.nio.charset.Charset.isSupported(String)</a> but handles more formats</p>
	/// @param name  the name of the requested charset; may be either a canonical name or an alias, null returns false
	/// @return {@code true} if the charset is available in the current Java virtual machine
	/// @deprecated Please use {@link Charset#isSupported(String)} instead, although be aware that {@code null}
	/// values are not accepted by that method and an {@link IllegalCharsetNameException} may be thrown.
	pub fn is_supported(name: &java::lang::String) -> bool {
		if name == null {
			return false;
		}
		let r0 = 'try0: {
			return Charset::isSupported(name);
			break 'try0 Ok(());
		};
		match r0 {
			Err(ex) if java::lang::instance_of::<IllegalCharsetNameException>(ex) => {
				return false;
			},
			Err(_) => {
				return false;
			},
			Ok(_) => {
				return Charset::isSupported(name);
			}
		}
	}

	pub fn new() -> crate::org::apache::commons::lang3::char_encoding::CharEncoding {
		let mut self_ = CharEncoding;
	// empty
		self_
	}
}

pub static ISO_8859_1: java::lang::String = StandardCharsets::ISO_8859_1.name();

pub static US_ASCII: java::lang::String = StandardCharsets::US_ASCII.name();

pub static UTF_16: java::lang::String = StandardCharsets::UTF_16.name();

pub static UTF_16BE: java::lang::String = StandardCharsets::UTF_16BE.name();

pub static UTF_16LE: java::lang::String = StandardCharsets::UTF_16LE.name();

pub static UTF_8: java::lang::String = StandardCharsets::UTF_8.name();