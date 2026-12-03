use java::io::IOException;
use java::io::Writer;
use crate::org::apache::commons::lang3::text::translate::aggregate_translator::AggregateTranslator;
use crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator;
use crate::org::apache::commons::lang3::text::translate::entity_arrays::EntityArrays;
use crate::org::apache::commons::lang3::text::translate::java_unicode_escaper::JavaUnicodeEscaper;
use crate::org::apache::commons::lang3::text::translate::lookup_translator::LookupTranslator;
use crate::org::apache::commons::lang3::text::translate::numeric_entity_escaper::NumericEntityEscaper;
use crate::org::apache::commons::lang3::text::translate::numeric_entity_unescaper::NumericEntityUnescaper;
use crate::org::apache::commons::lang3::text::translate::octal_unescaper::OctalUnescaper;
use crate::org::apache::commons::lang3::text::translate::unicode_unescaper::UnicodeUnescaper;
use crate::org::apache::commons::lang3::text::translate::unicode_unpaired_surrogate_remover::UnicodeUnpairedSurrogateRemover;

/// Escapes and unescapes {@link String}s for
/// Java, Java Script, HTML and XML.
/// <p>#ThreadSafe#</p>
/// @since 2.0
/// @deprecated As of 3.6, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/StringEscapeUtils.html">
/// StringEscapeUtils</a> instead.
pub struct StringEscapeUtils;

impl StringEscapeUtils {
	/* ESCAPE TRANSLATORS */
	/* UNESCAPE TRANSLATORS */
	/// Translator object for unescaping escaped Java.
	/// While {@link #unescapeJava(String)} is the expected method of use, this
	/// object allows the Java unescaping functionality to be used
	/// as the foundation for a custom translator.
	/// @since 3.0
	/* Helper functions */
	/// Returns a {@link String} value for a CSV column enclosed in double quotes,
	/// if required.
	/// <p>If the value contains a comma, newline or double quote, then the
	/// String value is returned enclosed in double quotes.</p>
	/// <p>Any double quote characters in the value are escaped with another double quote.</p>
	/// <p>If the value does not contain a comma, newline or double quote, then the
	/// String value is returned unchanged.</p>
	/// see <a href="https://en.wikipedia.org/wiki/Comma-separated_values">Wikipedia</a> and
	/// <a href="https://datatracker.ietf.org/doc/html/rfc4180">RFC 4180</a>.
	/// @param input the input CSV column String, may be null
	/// @return the input String, enclosed in double quotes if the value contains a comma,
	/// newline or double quote, {@code null} if null string input
	/// @since 2.4
	pub fn escape_csv(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::ESCAPE_CSV.translate(input)?;
	}

	/// Escapes the characters in a {@link String} using EcmaScript String rules.
	/// <p>Escapes any values it finds into their EcmaScript String form.
	/// Deals correctly with quotes and control-chars (tab, backslash, cr, ff, etc.) </p>
	/// <p>So a tab becomes the characters {@code '\\'} and
	/// {@code 't'}.</p>
	/// <p>The only difference between Java strings and EcmaScript strings
	/// is that in EcmaScript, a single quote and forward-slash (/) are escaped.</p>
	/// <p>Note that EcmaScript is best known by the JavaScript and ActionScript dialects.</p>
	/// <p>Example:</p>
	/// <pre>
	/// input string: He didn't say, "Stop!"
	/// output string: He didn\'t say, \"Stop!\"
	/// </pre>
	/// @param input  String to escape values in, may be null
	/// @return String with escaped values, {@code null} if null string input
	/// @since 3.0
	pub fn escape_ecma_script(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::ESCAPE_ECMASCRIPT.translate(input)?;
	}

	/// Escapes the characters in a {@link String} using HTML entities.
	/// <p>Supports only the HTML 3.0 entities.</p>
	/// @param input  the {@link String} to escape, may be null
	/// @return a new escaped {@link String}, {@code null} if null string input
	/// @since 3.0
	pub fn escape_html3(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::ESCAPE_HTML3.translate(input)?;
	}

	/// Escapes the characters in a {@link String} using HTML entities.
	/// <p>
	/// For example:
	/// </p>
	/// <p>{@code "bread" &amp; "butter"}</p>
	/// becomes:
	/// <p>
	/// {@code &amp;quot;bread&amp;quot; &amp;amp; &amp;quot;butter&amp;quot;}.
	/// </p>
	/// <p>Supports all known HTML 4.0 entities, including funky accents.
	/// Note that the commonly used apostrophe escape character (&amp;apos;)
	/// is not a legal entity and so is not supported).</p>
	/// @param input  the {@link String} to escape, may be null
	/// @return a new escaped {@link String}, {@code null} if null string input
	/// @see <a href="https://web.archive.org/web/20060225074150/https://hotwired.lycos.com/webmonkey/reference/special_characters/">ISO Entities</a>
	/// @see <a href="https://www.w3.org/TR/REC-html32#latin1">HTML 3.2 Character Entities for ISO Latin-1</a>
	/// @see <a href="https://www.w3.org/TR/REC-html40/sgml/entities.html">HTML 4.0 Character entity references</a>
	/// @see <a href="https://www.w3.org/TR/html401/charset.html#h-5.3">HTML 4.01 Character References</a>
	/// @see <a href="https://www.w3.org/TR/html401/charset.html#code-position">HTML 4.01 Code positions</a>
	/// @since 3.0
	pub fn escape_html4(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::ESCAPE_HTML4.translate(input)?;
	}

	/// Escapes the characters in a {@link String} using Java String rules.
	/// <p>Deals correctly with quotes and control-chars (tab, backslash, cr, ff, etc.) </p>
	/// <p>So a tab becomes the characters {@code '\\'} and
	/// {@code 't'}.</p>
	/// <p>The only difference between Java strings and JavaScript strings
	/// is that in JavaScript, a single quote and forward-slash (/) are escaped.</p>
	/// <p>Example:</p>
	/// <pre>
	/// input string: He didn't say, "Stop!"
	/// output string: He didn't say, \"Stop!\"
	/// </pre>
	/// @param input  String to escape values in, may be null
	/// @return String with escaped values, {@code null} if null string input
	pub fn escape_java(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::ESCAPE_JAVA.translate(input)?;
	}

	/// Escapes the characters in a {@link String} using Json String rules.
	/// <p>Escapes any values it finds into their Json String form.
	/// Deals correctly with quotes and control-chars (tab, backslash, cr, ff, etc.) </p>
	/// <p>So a tab becomes the characters {@code '\\'} and
	/// {@code 't'}.</p>
	/// <p>The only difference between Java strings and Json strings
	/// is that in Json, forward-slash (/) is escaped.</p>
	/// <p>See https://www.ietf.org/rfc/rfc4627.txt for further details.</p>
	/// <p>Example:</p>
	/// <pre>
	/// input string: He didn't say, "Stop!"
	/// output string: He didn't say, \"Stop!\"
	/// </pre>
	/// @param input  String to escape values in, may be null
	/// @return String with escaped values, {@code null} if null string input
	/// @since 3.2
	pub fn escape_json(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::ESCAPE_JSON.translate(input)?;
	}

	/// Escapes the characters in a {@link String} using XML entities.
	/// <p>For example: {@code "bread" & "butter"} =&gt;
	/// {@code &quot;bread&quot; &amp; &quot;butter&quot;}.
	/// </p>
	/// <p>Supports only the five basic XML entities (gt, lt, quot, amp, apos).
	/// Does not support DTDs or external entities.</p>
	/// <p>Note that Unicode characters greater than 0x7f are as of 3.0, no longer
	/// escaped. If you still wish this functionality, you can achieve it
	/// via the following:
	/// {@code StringEscapeUtils.ESCAPE_XML.with( NumericEntityEscaper.between(0x7f, Integer.MAX_VALUE));}</p>
	/// @param input  the {@link String} to escape, may be null
	/// @return a new escaped {@link String}, {@code null} if null string input
	/// @see #unescapeXml(String)
	/// @deprecated Use {@link #escapeXml10(java.lang.String)} or {@link #escapeXml11(java.lang.String)} instead.
	pub fn escape_xml(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::ESCAPE_XML.translate(input)?;
	}

	/// Escapes the characters in a {@link String} using XML entities.
	/// <p>
	/// For example:
	/// </p>
	/// <pre>{@code
	/// "bread" & "butter"
	/// }</pre>
	/// <p>
	/// converts to:
	/// </p>
	/// <pre>
	/// {@code
	/// &quot;bread&quot; &amp; &quot;butter&quot;
	/// }
	/// </pre>
	/// <p>
	/// Note that XML 1.0 is a text-only format: it cannot represent control characters or unpaired Unicode surrogate code points, even after escaping. The
	/// method {@code escapeXml10} will remove characters that do not fit in the following ranges:
	/// </p>
	/// <p>
	/// {@code #x9 | #xA | #xD | [#x20-#xD7FF] | [#xE000-#xFFFD] | [#x10000-#x10FFFF]}
	/// </p>
	/// <p>
	/// Though not strictly necessary, {@code escapeXml10} will escape characters in the following ranges:
	/// </p>
	/// <p>
	/// {@code [#x7F-#x84] | [#x86-#x9F]}
	/// </p>
	/// <p>
	/// The returned string can be inserted into a valid XML 1.0 or XML 1.1 document. If you want to allow more non-text characters in an XML 1.1 document, use
	/// {@link #escapeXml11(String)}.
	/// </p>
	/// @param input the {@link String} to escape, may be null
	/// @return a new escaped {@link String}, {@code null} if null string input
	/// @see #unescapeXml(String)
	/// @since 3.3
	pub fn escape_xml10(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::ESCAPE_XML10.translate(input)?;
	}

	/// Escapes the characters in a {@link String} using XML entities.
	/// <p>For example: {@code "bread" & "butter"} =&gt;
	/// {@code &quot;bread&quot; &amp; &quot;butter&quot;}.
	/// </p>
	/// <p>XML 1.1 can represent certain control characters, but it cannot represent
	/// the null byte or unpaired Unicode surrogate code points, even after escaping.
	/// {@code escapeXml11} will remove characters that do not fit in the following
	/// ranges:</p>
	/// <p>{@code [#x1-#xD7FF] | [#xE000-#xFFFD] | [#x10000-#x10FFFF]}</p>
	/// <p>{@code escapeXml11} will escape characters in the following ranges:</p>
	/// <p>{@code [#x1-#x8] | [#xB-#xC] | [#xE-#x1F] | [#x7F-#x84] | [#x86-#x9F]}</p>
	/// <p>The returned string can be inserted into a valid XML 1.1 document. Do not
	/// use it for XML 1.0 documents.</p>
	/// @param input  the {@link String} to escape, may be null
	/// @return a new escaped {@link String}, {@code null} if null string input
	/// @see #unescapeXml(String)
	/// @since 3.3
	pub fn escape_xml11(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::ESCAPE_XML11.translate(input)?;
	}

	/// Returns a {@link String} value for an unescaped CSV column.
	/// <p>If the value is enclosed in double quotes, and contains a comma, newline
	/// or double quote, then quotes are removed.
	/// </p>
	/// <p>Any double quote escaped characters (a pair of double quotes) are unescaped
	/// to just one double quote.</p>
	/// <p>If the value is not enclosed in double quotes, or is and does not contain a
	/// comma, newline or double quote, then the String value is returned unchanged.</p>
	/// see <a href="https://en.wikipedia.org/wiki/Comma-separated_values">Wikipedia</a> and
	/// <a href="https://datatracker.ietf.org/doc/html/rfc4180">RFC 4180</a>.
	/// @param input the input CSV column String, may be null
	/// @return the input String, with enclosing double quotes removed and embedded double
	/// quotes unescaped, {@code null} if null string input
	/// @since 2.4
	pub fn unescape_csv(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::UNESCAPE_CSV.translate(input)?;
	}

	/// Unescapes any EcmaScript literals found in the {@link String}.
	/// <p>For example, it will turn a sequence of {@code '\'} and {@code 'n'}
	/// into a newline character, unless the {@code '\'} is preceded by another
	/// {@code '\'}.</p>
	/// @see #unescapeJava(String)
	/// @param input  the {@link String} to unescape, may be null
	/// @return A new unescaped {@link String}, {@code null} if null string input
	/// @since 3.0
	pub fn unescape_ecma_script(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::UNESCAPE_ECMASCRIPT.translate(input)?;
	}

	/// Unescapes a string containing entity escapes to a string
	/// containing the actual Unicode characters corresponding to the
	/// escapes. Supports only HTML 3.0 entities.
	/// @param input  the {@link String} to unescape, may be null
	/// @return a new unescaped {@link String}, {@code null} if null string input
	/// @since 3.0
	pub fn unescape_html3(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::UNESCAPE_HTML3.translate(input)?;
	}

	/// Unescapes a string containing entity escapes to a string
	/// containing the actual Unicode characters corresponding to the
	/// escapes. Supports HTML 4.0 entities.
	/// <p>For example, the string {@code "&lt;Fran&ccedil;ais&gt;"}
	/// will become {@code "<Français>"}</p>
	/// <p>If an entity is unrecognized, it is left alone, and inserted
	/// verbatim into the result string. e.g. {@code "&gt;&zzzz;x"} will
	/// become {@code ">&zzzz;x"}.</p>
	/// @param input  the {@link String} to unescape, may be null
	/// @return a new unescaped {@link String}, {@code null} if null string input
	/// @since 3.0
	pub fn unescape_html4(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::UNESCAPE_HTML4.translate(input)?;
	}

	/// Unescapes any Java literals found in the {@link String}.
	/// For example, it will turn a sequence of {@code '\'} and
	/// {@code 'n'} into a newline character, unless the {@code '\'}
	/// is preceded by another {@code '\'}.
	/// @param input  the {@link String} to unescape, may be null
	/// @return a new unescaped {@link String}, {@code null} if null string input
	pub fn unescape_java(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::UNESCAPE_JAVA.translate(input)?;
	}

	/// Unescapes any Json literals found in the {@link String}.
	/// <p>For example, it will turn a sequence of {@code '\'} and {@code 'n'}
	/// into a newline character, unless the {@code '\'} is preceded by another
	/// {@code '\'}.</p>
	/// @see #unescapeJava(String)
	/// @param input  the {@link String} to unescape, may be null
	/// @return A new unescaped {@link String}, {@code null} if null string input
	/// @since 3.2
	pub fn unescape_json(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::UNESCAPE_JSON.translate(input)?;
	}

	/// Unescapes a string containing XML entity escapes to a string
	/// containing the actual Unicode characters corresponding to the
	/// escapes.
	/// <p>Supports only the five basic XML entities (gt, lt, quot, amp, apos).
	/// Does not support DTDs or external entities.</p>
	/// <p>Note that numerical \\u Unicode codes are unescaped to their respective
	/// Unicode characters. This may change in future releases.</p>
	/// @param input  the {@link String} to unescape, may be null
	/// @return a new unescaped {@link String}, {@code null} if null string input
	/// @see #escapeXml(String)
	/// @see #escapeXml10(String)
	/// @see #escapeXml11(String)
	pub fn unescape_xml(input: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_escape_utils::UNESCAPE_XML.translate(input)?;
	}

	pub fn new() -> crate::org::apache::commons::lang3::string_escape_utils::StringEscapeUtils {
		let mut self_ = StringEscapeUtils;
	// empty
		self_
	}
}

pub static ESCAPE_JAVA: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = LookupTranslator::new(&[&["\"", "\\\""], &["\\", "\\\\"]]).with(LookupTranslator::new(&EntityArrays::j_a_v_a__c_t_r_l__c_h_a_r_s__e_s_c_a_p_e())).with(&JavaUnicodeEscaper::outside_of(32, 0x7f));

pub static ESCAPE_ECMASCRIPT: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = AggregateTranslator::new(LookupTranslator::new(&[&["'", "\\'"], &["\"", "\\\""], &["\\", "\\\\"], &["/", "\\/"]]), LookupTranslator::new(&EntityArrays::j_a_v_a__c_t_r_l__c_h_a_r_s__e_s_c_a_p_e()), &JavaUnicodeEscaper::outside_of(32, 0x7f));

pub static ESCAPE_JSON: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = AggregateTranslator::new(LookupTranslator::new(&[&["\"", "\\\""], &["\\", "\\\\"], &["/", "\\/"]]), LookupTranslator::new(&EntityArrays::j_a_v_a__c_t_r_l__c_h_a_r_s__e_s_c_a_p_e()), &JavaUnicodeEscaper::outside_of(32, 0x7f));

pub static ESCAPE_XML: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = AggregateTranslator::new(LookupTranslator::new(&EntityArrays::b_a_s_i_c__e_s_c_a_p_e()), LookupTranslator::new(&EntityArrays::a_p_o_s__e_s_c_a_p_e()));

pub static ESCAPE_XML10: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = AggregateTranslator::new(LookupTranslator::new(&EntityArrays::b_a_s_i_c__e_s_c_a_p_e()), LookupTranslator::new(&EntityArrays::a_p_o_s__e_s_c_a_p_e()), LookupTranslator::new(&[&["\u0000", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0001", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0002", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0003", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0004", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0005", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0006", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0007", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0008", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u000b", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u000c", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u000e", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u000f", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0010", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0011", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0012", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0013", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0014", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0015", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0016", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0017", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0018", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u0019", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u001a", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u001b", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u001c", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u001d", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u001e", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u001f", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\ufffe", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\uffff", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY]]), &NumericEntityEscaper::between(0x7f, 0x84), &NumericEntityEscaper::between(0x86, 0x9f), UnicodeUnpairedSurrogateRemover::new());

pub static ESCAPE_XML11: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = AggregateTranslator::new(LookupTranslator::new(&EntityArrays::b_a_s_i_c__e_s_c_a_p_e()), LookupTranslator::new(&EntityArrays::a_p_o_s__e_s_c_a_p_e()), LookupTranslator::new(&[&["\u0000", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\u000b", "&#11;"], &["\u000c", "&#12;"], &["\ufffe", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY], &["\uffff", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY]]), &NumericEntityEscaper::between(0x1, 0x8), &NumericEntityEscaper::between(0xe, 0x1f), &NumericEntityEscaper::between(0x7f, 0x84), &NumericEntityEscaper::between(0x86, 0x9f), UnicodeUnpairedSurrogateRemover::new());

pub static ESCAPE_HTML3: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = AggregateTranslator::new(LookupTranslator::new(&EntityArrays::b_a_s_i_c__e_s_c_a_p_e()), LookupTranslator::new(&EntityArrays::i_s_o8859_1__e_s_c_a_p_e()));

pub static ESCAPE_HTML4: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = AggregateTranslator::new(LookupTranslator::new(&EntityArrays::b_a_s_i_c__e_s_c_a_p_e()), LookupTranslator::new(&EntityArrays::i_s_o8859_1__e_s_c_a_p_e()), LookupTranslator::new(&EntityArrays::h_t_m_l40__e_x_t_e_n_d_e_d__e_s_c_a_p_e()));

pub static ESCAPE_CSV: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = CsvEscaper::new();

pub static UNESCAPE_JAVA: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = AggregateTranslator::new(// .between('\1', '\377'),
OctalUnescaper::new(), UnicodeUnescaper::new(), LookupTranslator::new(&EntityArrays::j_a_v_a__c_t_r_l__c_h_a_r_s__u_n_e_s_c_a_p_e()), LookupTranslator::new(&[&["\\\\", "\\"], &["\\\"", "\""], &["\\'", "'"], &["\\", ""]]));

pub static UNESCAPE_ECMASCRIPT: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = crate::org::apache::commons::lang3::string_escape_utils::UNESCAPE_JAVA;

pub static UNESCAPE_JSON: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = crate::org::apache::commons::lang3::string_escape_utils::UNESCAPE_JAVA;

pub static UNESCAPE_HTML3: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = AggregateTranslator::new(LookupTranslator::new(&EntityArrays::b_a_s_i_c__u_n_e_s_c_a_p_e()), LookupTranslator::new(&EntityArrays::i_s_o8859_1__u_n_e_s_c_a_p_e()), NumericEntityUnescaper::new());

pub static UNESCAPE_HTML4: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = AggregateTranslator::new(LookupTranslator::new(&EntityArrays::b_a_s_i_c__u_n_e_s_c_a_p_e()), LookupTranslator::new(&EntityArrays::i_s_o8859_1__u_n_e_s_c_a_p_e()), LookupTranslator::new(&EntityArrays::h_t_m_l40__e_x_t_e_n_d_e_d__u_n_e_s_c_a_p_e()), NumericEntityUnescaper::new());

pub static UNESCAPE_XML: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = AggregateTranslator::new(LookupTranslator::new(&EntityArrays::b_a_s_i_c__u_n_e_s_c_a_p_e()), LookupTranslator::new(&EntityArrays::a_p_o_s__u_n_e_s_c_a_p_e()), NumericEntityUnescaper::new());

pub static UNESCAPE_CSV: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator = CsvUnescaper::new();

struct CsvEscaper {
	base: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator,
}

impl CsvEscaper {
	const CSV_DELIMITER: u16 = ',';

	const CSV_QUOTE: u16 = '"';

	pub fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		if index != 0 {
			return Err(IllegalStateException::new("CsvEscaper should never reach the [1] index"));
		}
		if StringUtils::contains_none(&input.toString(), crate::org::apache::commons::lang3::string_escape_utils::CSV_SEARCH_CHARS) {
			out.write(&input.toString());
		} else {
			out.write(crate::org::apache::commons::lang3::string_escape_utils::CsvEscaper::CSV_QUOTE);
			out.write(&crate::org::apache::commons::lang3::strings::CS.replace(&input.toString(), crate::org::apache::commons::lang3::string_escape_utils::CSV_QUOTE_STR, crate::org::apache::commons::lang3::string_escape_utils::CSV_QUOTE_STR + crate::org::apache::commons::lang3::string_escape_utils::CSV_QUOTE_STR));
			out.write(crate::org::apache::commons::lang3::string_escape_utils::CsvEscaper::CSV_QUOTE);
		}
		return Character::codePointCount(input, 0, &input.length());
	}
}

static CSV_QUOTE_STR: java::lang::String = String::valueOf(crate::org::apache::commons::lang3::string_escape_utils::CsvEscaper::CSV_QUOTE);

static CSV_SEARCH_CHARS: &[u16] = &[crate::org::apache::commons::lang3::string_escape_utils::CsvEscaper::CSV_DELIMITER, crate::org::apache::commons::lang3::string_escape_utils::CsvEscaper::CSV_QUOTE, crate::org::apache::commons::lang3::char_utils::CharUtils::CR, crate::org::apache::commons::lang3::char_utils::CharUtils::LF];

struct CsvUnescaper {
	base: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator,
}

impl CsvUnescaper {
	const CSV_DELIMITER: u16 = ',';

	const CSV_QUOTE: u16 = '"';

	pub fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		if index != 0 {
			return Err(IllegalStateException::new("CsvUnescaper should never reach the [1] index"));
		}
		if input.charAt(0) != crate::org::apache::commons::lang3::string_escape_utils::CsvUnescaper::CSV_QUOTE || input.charAt(input.length() - 1) != crate::org::apache::commons::lang3::string_escape_utils::CsvUnescaper::CSV_QUOTE {
			out.write(&input.toString());
			return Character::codePointCount(input, 0, &input.length());
		}
		// strip quotes
		/* final */ let quoteless: String = input.subSequence(1, input.length() - 1).toString();
		if StringUtils::contains_any(quoteless, crate::org::apache::commons::lang3::string_escape_utils::CSV_SEARCH_CHARS) {
			// deal with escaped quotes; ie) ""
			out.write(&crate::org::apache::commons::lang3::strings::CS.replace(quoteless, crate::org::apache::commons::lang3::string_escape_utils::CSV_QUOTE_STR + crate::org::apache::commons::lang3::string_escape_utils::CSV_QUOTE_STR, crate::org::apache::commons::lang3::string_escape_utils::CSV_QUOTE_STR));
		} else {
			out.write(&input.toString());
		}
		return Character::codePointCount(input, 0, &input.length());
	}
}

static CSV_QUOTE_STR: java::lang::String = String::valueOf(crate::org::apache::commons::lang3::string_escape_utils::CsvUnescaper::CSV_QUOTE);

static CSV_SEARCH_CHARS: &[u16] = &[crate::org::apache::commons::lang3::string_escape_utils::CsvUnescaper::CSV_DELIMITER, crate::org::apache::commons::lang3::string_escape_utils::CsvUnescaper::CSV_QUOTE, crate::org::apache::commons::lang3::char_utils::CharUtils::CR, crate::org::apache::commons::lang3::char_utils::CharUtils::LF];