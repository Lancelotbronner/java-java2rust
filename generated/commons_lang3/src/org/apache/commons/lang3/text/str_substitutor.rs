use java::util::ArrayList;
use java::util::Enumeration;
use java::util::HashMap;
use java::util::List;
use java::util::Map;
use java::util::Objects;
use java::util::Properties;
use crate::org::apache::commons::lang3::string_utils::StringUtils;

/// Substitutes variables within a string by values.
/// <p>
/// This class takes a piece of text and substitutes all the variables within it.
/// The default definition of a variable is {@code ${variableName}}.
/// The prefix and suffix can be changed via constructors and set methods.
/// </p>
/// <p>
/// Variable values are typically resolved from a map, but could also be resolved
/// from system properties, or by supplying a custom variable resolver.
/// </p>
/// <p>
/// The simplest example is to use this class to replace Java System properties. For example:
/// </p>
/// <pre>
/// StrSubstitutor.replaceSystemProperties(
/// "You are running with java.version = ${java.version} and os.name = ${os.name}.");
/// </pre>
/// <p>
/// Typical usage of this class follows the following pattern: First an instance is created
/// and initialized with the map that contains the values for the available variables.
/// If a prefix and/or suffix for variables should be used other than the default ones,
/// the appropriate settings can be performed. After that the {@code replace()}
/// method can be called passing in the source text for interpolation. In the returned
/// text all variable references (as long as their values are known) will be resolved.
/// The following example demonstrates this:
/// </p>
/// <pre>
/// Map valuesMap = HashMap();
/// valuesMap.put(&quot;animal&quot;, &quot;quick brown fox&quot;);
/// valuesMap.put(&quot;target&quot;, &quot;lazy dog&quot;);
/// String templateString = &quot;The ${animal} jumps over the ${target}.&quot;;
/// StrSubstitutor sub = new StrSubstitutor(valuesMap);
/// String resolvedString = sub.replace(templateString);
/// </pre>
/// yielding:
/// <pre>
/// The quick brown fox jumps over the lazy dog.
/// </pre>
/// <p>
/// Also, this class allows to set a default value for unresolved variables.
/// The default value for a variable can be appended to the variable name after the variable
/// default value delimiter. The default value of the variable default value delimiter is ':-',
/// as in bash and other *nix shells, as those are arguably where the default ${} delimiter set originated.
/// The variable default value delimiter can be manually set by calling {@link #setValueDelimiterMatcher(StrMatcher)},
/// {@link #setValueDelimiter(char)} or {@link #setValueDelimiter(String)}.
/// The following shows an example with variable default value settings:
/// </p>
/// <pre>
/// Map valuesMap = HashMap();
/// valuesMap.put(&quot;animal&quot;, &quot;quick brown fox&quot;);
/// valuesMap.put(&quot;target&quot;, &quot;lazy dog&quot;);
/// String templateString = &quot;The ${animal} jumps over the ${target}. ${undefined.number:-1234567890}.&quot;;
/// StrSubstitutor sub = new StrSubstitutor(valuesMap);
/// String resolvedString = sub.replace(templateString);
/// </pre>
/// <p>
/// yielding:
/// </p>
/// <pre>
/// The quick brown fox jumps over the lazy dog. 1234567890.
/// </pre>
/// <p>
/// In addition to this usage pattern there are some static convenience methods that
/// cover the most common use cases. These methods can be used without the need of
/// manually creating an instance. However if multiple replace operations are to be
/// performed, creating and reusing an instance of this class will be more efficient.
/// </p>
/// <p>
/// Variable replacement works in a recursive way. Thus, if a variable value contains
/// a variable then that variable will also be replaced. Cyclic replacements are
/// detected and will cause an exception to be thrown.
/// </p>
/// <p>
/// Sometimes the interpolation's result must contain a variable prefix. As an example
/// take the following source text:
/// </p>
/// <pre>
/// The variable ${${name}} must be used.
/// </pre>
/// <p>
/// Here only the variable's name referred to in the text should be replaced resulting
/// in the text (assuming that the value of the {@code name} variable is {@code x}):
/// </p>
/// <pre>
/// The variable ${x} must be used.
/// </pre>
/// <p>
/// To achieve this effect there are two possibilities: Either set a different prefix
/// and suffix for variables which do not conflict with the result text you want to
/// produce. The other possibility is to use the escape character, by default '$'.
/// If this character is placed before a variable reference, this reference is ignored
/// and won't be replaced. For example:
/// </p>
/// <pre>
/// The variable $${${name}} must be used.
/// </pre>
/// <p>
/// In some complex scenarios you might even want to perform substitution in the
/// names of variables, for instance:
/// </p>
/// <pre>
/// ${jre-${java.specification.version}}
/// </pre>
/// <p>
/// {@link StrSubstitutor} supports this recursive substitution in variable
/// names, but it has to be enabled explicitly by setting the
/// {@link #setEnableSubstitutionInVariables(boolean) enableSubstitutionInVariables}
/// property to <strong>true</strong>.
/// </p>
/// <p>
/// This class is <strong>not</strong> thread safe.
/// </p>
/// @since 2.2
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/StringSubstitutor.html">
/// StringSubstitutor</a>.
pub struct StrSubstitutor {
	escape_char: u16,
	prefix_matcher: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher,
	suffix_matcher: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher,
	value_delimiter_matcher: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher,
	variable_resolver: crate::org::apache::commons::lang3::text::str_lookup::StrLookup,
	enable_substitution_in_variables: bool,
	preserve_escapes: bool,
}

impl StrSubstitutor {
	pub const DEFAULT_ESCAPE: u16 = '$';

	/// Replaces all the occurrences of variables in the given source object with
	/// their matching values from the map.
	/// @param <V> the type of the values in the map.
	/// @param source  the source text containing the variables to substitute, null returns null.
	/// @param valueMap  the map with the values, may be null.
	/// @return the result of the replace operation.
	pub fn replace<V>(source: &java::lang::Object, value_map: &java::util::Map) -> java::lang::String {
		return StrSubstitutor::new(value_map).replace(source);
	}

	/// Replaces all the occurrences of variables in the given source object with
	/// their matching values from the map. This method allows to specify a
	/// custom variable prefix and suffix.
	/// @param <V> the type of the values in the map.
	/// @param source  the source text containing the variables to substitute, null returns null.
	/// @param valueMap  the map with the values, may be null.
	/// @param prefix  the prefix of variables, not null.
	/// @param suffix  the suffix of variables, not null.
	/// @return the result of the replace operation.
	/// @throws IllegalArgumentException if the prefix or suffix is null.
	pub fn replace<V>(source: &java::lang::Object, value_map: &java::util::Map, prefix: &java::lang::String, suffix: &java::lang::String) -> java::lang::String {
		return StrSubstitutor::new(value_map, prefix, suffix).replace(source);
	}

	/// Replaces all the occurrences of variables in the given source object with their matching
	/// values from the properties.
	/// @param source the source text containing the variables to substitute, null returns null.
	/// @param valueProperties the properties with values, may be null.
	/// @return the result of the replace operation.
	pub fn replace(source: &java::lang::Object, value_properties: &java::util::Properties) -> java::lang::String {
		if value_properties == null {
			return source.toString();
		}
		/* final */ let value_map: Map = HashMap::new();
		/* final */ let prop_names: Enumeration = value_properties.propertyNames();
		while prop_names.hasMoreElements() {
			/* final */ let prop_name: String = String::valueOf(&prop_names.nextElement());
			/* final */ let prop_value: String = value_properties.getProperty(prop_name);
			value_map.put(prop_name, prop_value);
		}
		return crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor::replace(source, value_map);
	}

	/// Replaces all the occurrences of variables in the given source object with
	/// their matching values from the system properties.
	/// @param source  the source text containing the variables to substitute, null returns null.
	/// @return the result of the replace operation.
	pub fn replace_system_properties(source: &java::lang::Object) -> java::lang::String {
		return StrSubstitutor::new(&StrLookup::system_properties_lookup()).replace(source);
	}

	pub fn new() -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		let mut self_ = StrSubstitutor::new(null, crate::org::apache::commons::lang3::text::str_substitutor::DEFAULT_PREFIX, crate::org::apache::commons::lang3::text::str_substitutor::DEFAULT_SUFFIX, crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor::DEFAULT_ESCAPE);
		self_
	}

	pub fn new<V>(value_map: &java::util::Map) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		let mut self_ = StrSubstitutor::new(&StrLookup::map_lookup(value_map), crate::org::apache::commons::lang3::text::str_substitutor::DEFAULT_PREFIX, crate::org::apache::commons::lang3::text::str_substitutor::DEFAULT_SUFFIX, crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor::DEFAULT_ESCAPE);
		self_
	}

	pub fn new<V>(value_map: &java::util::Map, prefix: &java::lang::String, suffix: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		let mut self_ = StrSubstitutor::new(&StrLookup::map_lookup(value_map), prefix, suffix, crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor::DEFAULT_ESCAPE);
		self_
	}

	pub fn new<V>(value_map: &java::util::Map, prefix: &java::lang::String, suffix: &java::lang::String, escape: u16) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		let mut self_ = StrSubstitutor::new(&StrLookup::map_lookup(value_map), prefix, suffix, escape);
		self_
	}

	pub fn new<V>(value_map: &java::util::Map, prefix: &java::lang::String, suffix: &java::lang::String, escape: u16, value_delimiter: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		let mut self_ = StrSubstitutor::new(&StrLookup::map_lookup(value_map), prefix, suffix, escape, value_delimiter);
		self_
	}

	pub fn new(variable_resolver: &crate::org::apache::commons::lang3::text::str_lookup::StrLookup) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		let mut self_ = StrSubstitutor::new(variable_resolver, crate::org::apache::commons::lang3::text::str_substitutor::DEFAULT_PREFIX, crate::org::apache::commons::lang3::text::str_substitutor::DEFAULT_SUFFIX, crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor::DEFAULT_ESCAPE);
		self_
	}

	pub fn new(variable_resolver: &crate::org::apache::commons::lang3::text::str_lookup::StrLookup, prefix: &java::lang::String, suffix: &java::lang::String, escape: u16) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		let mut self_ = StrSubstitutor {
			escape_char: 0,
			prefix_matcher: null,
			suffix_matcher: null,
			value_delimiter_matcher: null,
			variable_resolver: null,
			enable_substitution_in_variables: false,
			preserve_escapes: false,
		};

		self_.set_variable_resolver(variable_resolver);
		self_.set_variable_prefix(prefix);
		self_.set_variable_suffix(suffix);
		self_.set_escape_char(escape);
		self_.set_value_delimiter_matcher(crate::org::apache::commons::lang3::text::str_substitutor::DEFAULT_VALUE_DELIMITER);
		self_
	}

	pub fn new(variable_resolver: &crate::org::apache::commons::lang3::text::str_lookup::StrLookup, prefix: &java::lang::String, suffix: &java::lang::String, escape: u16, value_delimiter: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		let mut self_ = StrSubstitutor {
			escape_char: 0,
			prefix_matcher: null,
			suffix_matcher: null,
			value_delimiter_matcher: null,
			variable_resolver: null,
			enable_substitution_in_variables: false,
			preserve_escapes: false,
		};

		self_.set_variable_resolver(variable_resolver);
		self_.set_variable_prefix(prefix);
		self_.set_variable_suffix(suffix);
		self_.set_escape_char(escape);
		self_.set_value_delimiter(value_delimiter);
		self_
	}

	pub fn new(variable_resolver: &crate::org::apache::commons::lang3::text::str_lookup::StrLookup, prefix_matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher, suffix_matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher, escape: u16) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		let mut self_ = StrSubstitutor::new(variable_resolver, prefix_matcher, suffix_matcher, escape, crate::org::apache::commons::lang3::text::str_substitutor::DEFAULT_VALUE_DELIMITER);
		self_
	}

	pub fn new(variable_resolver: &crate::org::apache::commons::lang3::text::str_lookup::StrLookup, prefix_matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher, suffix_matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher, escape: u16, value_delimiter_matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		let mut self_ = StrSubstitutor {
			escape_char: 0,
			prefix_matcher: null,
			suffix_matcher: null,
			value_delimiter_matcher: null,
			variable_resolver: null,
			enable_substitution_in_variables: false,
			preserve_escapes: false,
		};

		self_.set_variable_resolver(variable_resolver);
		self_.set_variable_prefix_matcher(prefix_matcher);
		self_.set_variable_suffix_matcher(suffix_matcher);
		self_.set_escape_char(escape);
		self_.set_value_delimiter_matcher(value_delimiter_matcher);
		self_
	}

	/// Checks if the specified variable is already in the stack (list) of variables.
	/// @param varName  the variable name to check.
	/// @param priorVariables  the list of prior variables.
	fn check_cyclic_substitution(&self, var_name: &java::lang::String, prior_variables: &java::util::List) /* thrown(java.lang.IllegalStateException) */ {
		if !prior_variables.contains(var_name) {
			return;
		}
		/* final */ let buf: StrBuilder = StrBuilder::new(256);
		buf.append("Infinite loop in property interpolation of ");
		buf.append(&prior_variables.remove(0));
		buf.append(": ");
		buf.append_with_separators(prior_variables, "->");
		return Err(IllegalStateException::new(&buf.to_string()));
	}

	/// Gets the escape character.
	/// @return the character used for escaping variable references
	pub fn get_escape_char(&self) -> u16 {
		return self.escapeChar;
	}

	/// Gets the variable default value delimiter matcher currently in use.
	/// <p>
	/// The variable default value delimiter is the character or characters that delimit the
	/// variable name and the variable default value. This delimiter is expressed in terms of a matcher
	/// allowing advanced variable default value delimiter matches.
	/// </p>
	/// <p>
	/// If it returns null, then the variable default value resolution is disabled.
	/// </p>
	/// @return the variable default value delimiter matcher in use, may be null.
	/// @since 3.2
	pub fn get_value_delimiter_matcher(&self) -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return self.value_delimiter_matcher;
	}

	/// Gets the variable prefix matcher currently in use.
	/// <p>
	/// The variable prefix is the character or characters that identify the
	/// start of a variable. This prefix is expressed in terms of a matcher
	/// allowing advanced prefix matches.
	/// </p>
	/// @return the prefix matcher in use.
	pub fn get_variable_prefix_matcher(&self) -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return self.prefix_matcher;
	}

	/// Gets the VariableResolver that is used to lookup variables.
	/// @return the VariableResolver.
	pub fn get_variable_resolver(&self) -> crate::org::apache::commons::lang3::text::str_lookup::StrLookup {
		return self.variableResolver;
	}

	/// Gets the variable suffix matcher currently in use.
	/// <p>
	/// The variable suffix is the character or characters that identify the
	/// end of a variable. This suffix is expressed in terms of a matcher
	/// allowing advanced suffix matches.
	/// </p>
	/// @return the suffix matcher in use.
	pub fn get_variable_suffix_matcher(&self) -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return self.suffix_matcher;
	}

	/// Tests whether substitution is done in variable names.
	/// @return the substitution in variable names flag.
	/// @since 3.0
	pub fn is_enable_substitution_in_variables(&self) -> bool {
		return self.enable_substitution_in_variables;
	}

	/// Tests whether escapes are preserved during substitution.
	/// @return the preserve escape flag.
	/// @since 3.5
	pub fn is_preserve_escapes(&self) -> bool {
		return self.preserve_escapes;
	}

	/// Replaces all the occurrences of variables with their matching values
	/// from the resolver using the given source array as a template.
	/// The array is not altered by this method.
	/// @param source  the character array to replace in, not altered, null returns null.
	/// @return the result of the replace operation.
	pub fn replace(&self, source: &[u16]) -> java::lang::String {
		if source == null {
			unimplemented!();
		}
		/* final */ let buf: StrBuilder = StrBuilder::new(source.length).append(source);
		self.substitute(buf, 0, source.length);
		return buf.to_string();
	}

	/// Replaces all the occurrences of variables with their matching values
	/// from the resolver using the given source array as a template.
	/// The array is not altered by this method.
	/// <p>
	/// Only the specified portion of the array will be processed.
	/// The rest of the array is not processed, and is not returned.
	/// </p>
	/// @param source  the character array to replace in, not altered, null returns null.
	/// @param offset  the start offset within the array, must be valid.
	/// @param length  the length within the array to be processed, must be valid.
	/// @return the result of the replace operation.
	pub fn replace(&self, source: &[u16], offset: i32, length: i32) -> java::lang::String {
		if source == null {
			unimplemented!();
		}
		/* final */ let buf: StrBuilder = StrBuilder::new(length).append(source, offset, length)?;
		self.substitute(buf, 0, length);
		return buf.to_string();
	}

	/// Replaces all the occurrences of variables with their matching values
	/// from the resolver using the given source as a template.
	/// The source is not altered by this method.
	/// @param source  the buffer to use as a template, not changed, null returns null.
	/// @return the result of the replace operation.
	/// @since 3.2
	pub fn replace(&self, source: &java::lang::CharSequence) -> java::lang::String {
		if source == null {
			unimplemented!();
		}
		return self.replace(source, 0, &source.length());
	}

	/// Replaces all the occurrences of variables with their matching values
	/// from the resolver using the given source as a template.
	/// The source is not altered by this method.
	/// <p>
	/// Only the specified portion of the buffer will be processed.
	/// The rest of the buffer is not processed, and is not returned.
	/// </p>
	/// @param source  the buffer to use as a template, not changed, null returns null.
	/// @param offset  the start offset within the array, must be valid.
	/// @param length  the length within the array to be processed, must be valid.
	/// @return the result of the replace operation.
	/// @since 3.2
	pub fn replace(&self, source: &java::lang::CharSequence, offset: i32, length: i32) -> java::lang::String {
		if source == null {
			unimplemented!();
		}
		/* final */ let buf: StrBuilder = StrBuilder::new(length).append(source, offset, length)?;
		self.substitute(buf, 0, length);
		return buf.to_string();
	}

	/// Replaces all the occurrences of variables in the given source object with
	/// their matching values from the resolver. The input source object is
	/// converted to a string using {@code toString} and is not altered.
	/// @param source  the source to replace in, null returns null.
	/// @return the result of the replace operation.
	pub fn replace(&self, source: &java::lang::Object) -> java::lang::String {
		if source == null {
			unimplemented!();
		}
		/* final */ let buf: StrBuilder = StrBuilder::new().append(source);
		self.substitute(buf, 0, &buf.length());
		return buf.to_string();
	}

	/// Replaces all the occurrences of variables with their matching values
	/// from the resolver using the given source builder as a template.
	/// The builder is not altered by this method.
	/// @param source  the builder to use as a template, not changed, null returns null.
	/// @return the result of the replace operation.
	pub fn replace(&self, source: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder) -> java::lang::String {
		if source == null {
			unimplemented!();
		}
		/* final */ let buf: StrBuilder = StrBuilder::new(&source.length()).append(source);
		self.substitute(buf, 0, &buf.length());
		return buf.to_string();
	}

	/// Replaces all the occurrences of variables with their matching values
	/// from the resolver using the given source builder as a template.
	/// The builder is not altered by this method.
	/// <p>
	/// Only the specified portion of the builder will be processed.
	/// The rest of the builder is not processed, and is not returned.
	/// </p>
	/// @param source  the builder to use as a template, not changed, null returns null.
	/// @param offset  the start offset within the array, must be valid.
	/// @param length  the length within the array to be processed, must be valid.
	/// @return the result of the replace operation.
	pub fn replace(&self, source: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder, offset: i32, length: i32) -> java::lang::String {
		if source == null {
			unimplemented!();
		}
		/* final */ let buf: StrBuilder = StrBuilder::new(length).append(source, offset, length)?;
		self.substitute(buf, 0, length);
		return buf.to_string();
	}

	/// Replaces all the occurrences of variables with their matching values
	/// from the resolver using the given source string as a template.
	/// @param source  the string to replace in, null returns null.
	/// @return the result of the replace operation.
	pub fn replace(&self, source: &java::lang::String) -> java::lang::String {
		if source == null {
			unimplemented!();
		}
		/* final */ let buf: StrBuilder = StrBuilder::new(source);
		if !self.substitute(buf, 0, &source.length()) {
			return source;
		}
		return buf.to_string();
	}

	/// Replaces all the occurrences of variables with their matching values
	/// from the resolver using the given source string as a template.
	/// <p>
	/// Only the specified portion of the string will be processed.
	/// The rest of the string is not processed, and is not returned.
	/// </p>
	/// @param source  the string to replace in, null returns null.
	/// @param offset  the start offset within the array, must be valid.
	/// @param length  the length within the array to be processed, must be valid.
	/// @return the result of the replace operation.
	pub fn replace(&self, source: &java::lang::String, offset: i32, length: i32) -> java::lang::String {
		if source == null {
			unimplemented!();
		}
		/* final */ let buf: StrBuilder = StrBuilder::new(length).append(source, offset, length)?;
		if !self.substitute(buf, 0, length) {
			return source.substring(offset, offset + length);
		}
		return buf.to_string();
	}

	/// Replaces all the occurrences of variables with their matching values
	/// from the resolver using the given source buffer as a template.
	/// The buffer is not altered by this method.
	/// @param source  the buffer to use as a template, not changed, null returns null.
	/// @return the result of the replace operation.
	pub fn replace(&self, source: &java::lang::StringBuffer) -> java::lang::String {
		if source == null {
			unimplemented!();
		}
		/* final */ let buf: StrBuilder = StrBuilder::new(&source.length()).append(source);
		self.substitute(buf, 0, &buf.length());
		return buf.to_string();
	}

	/// Replaces all the occurrences of variables with their matching values
	/// from the resolver using the given source buffer as a template.
	/// The buffer is not altered by this method.
	/// <p>
	/// Only the specified portion of the buffer will be processed.
	/// The rest of the buffer is not processed, and is not returned.
	/// </p>
	/// @param source  the buffer to use as a template, not changed, null returns null.
	/// @param offset  the start offset within the array, must be valid.
	/// @param length  the length within the array to be processed, must be valid.
	/// @return the result of the replace operation.
	pub fn replace(&self, source: &java::lang::StringBuffer, offset: i32, length: i32) -> java::lang::String {
		if source == null {
			unimplemented!();
		}
		/* final */ let buf: StrBuilder = StrBuilder::new(length).append(source, offset, length)?;
		self.substitute(buf, 0, length);
		return buf.to_string();
	}

	/// Replaces all the occurrences of variables within the given source
	/// builder with their matching values from the resolver.
	/// @param source  the builder to replace in, updated, null returns zero.
	/// @return true if altered.
	pub fn replace_in(&self, source: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder) -> bool {
		if source == null {
			return false;
		}
		return self.substitute(source, 0, &source.length());
	}

	/// Replaces all the occurrences of variables within the given source
	/// builder with their matching values from the resolver.
	/// <p>
	/// Only the specified portion of the builder will be processed.
	/// The rest of the builder is not processed, but it is not deleted.
	/// </p>
	/// @param source  the builder to replace in, null returns zero.
	/// @param offset  the start offset within the array, must be valid.
	/// @param length  the length within the builder to be processed, must be valid.
	/// @return true if altered.
	pub fn replace_in(&self, source: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder, offset: i32, length: i32) -> bool {
		if source == null {
			return false;
		}
		return self.substitute(source, offset, length);
	}

	/// Replaces all the occurrences of variables within the given source buffer
	/// with their matching values from the resolver.
	/// The buffer is updated with the result.
	/// @param source  the buffer to replace in, updated, null returns zero.
	/// @return true if altered.
	pub fn replace_in(&self, source: &java::lang::StringBuffer) -> bool {
		if source == null {
			return false;
		}
		return self.replace_in(source, 0, &source.length());
	}

	/// Replaces all the occurrences of variables within the given source buffer
	/// with their matching values from the resolver.
	/// The buffer is updated with the result.
	/// <p>
	/// Only the specified portion of the buffer will be processed.
	/// The rest of the buffer is not processed, but it is not deleted.
	/// </p>
	/// @param source  the buffer to replace in, updated, null returns zero.
	/// @param offset  the start offset within the array, must be valid.
	/// @param length  the length within the buffer to be processed, must be valid.
	/// @return true if altered.
	pub fn replace_in(&self, source: &java::lang::StringBuffer, offset: i32, length: i32) -> bool {
		if source == null {
			return false;
		}
		/* final */ let buf: StrBuilder = StrBuilder::new(length).append(source, offset, length)?;
		if !self.substitute(buf, 0, length) {
			return false;
		}
		source.replace(offset, offset + length, &buf.to_string());
		return true;
	}

	/// Replaces all the occurrences of variables within the given source buffer
	/// with their matching values from the resolver.
	/// The buffer is updated with the result.
	/// @param source  the buffer to replace in, updated, null returns zero.
	/// @return true if altered.
	/// @since 3.2
	pub fn replace_in(&self, source: &java::lang::StringBuilder) -> bool {
		if source == null {
			return false;
		}
		return self.replace_in(source, 0, &source.length());
	}

	/// Replaces all the occurrences of variables within the given source builder
	/// with their matching values from the resolver.
	/// The builder is updated with the result.
	/// <p>
	/// Only the specified portion of the buffer will be processed.
	/// The rest of the buffer is not processed, but it is not deleted.
	/// </p>
	/// @param source  the buffer to replace in, updated, null returns zero.
	/// @param offset  the start offset within the array, must be valid.
	/// @param length  the length within the buffer to be processed, must be valid.
	/// @return true if altered.
	/// @since 3.2
	pub fn replace_in(&self, source: &java::lang::StringBuilder, offset: i32, length: i32) -> bool {
		if source == null {
			return false;
		}
		/* final */ let buf: StrBuilder = StrBuilder::new(length).append(source, offset, length)?;
		if !self.substitute(buf, 0, length) {
			return false;
		}
		source.replace(offset, offset + length, &buf.to_string());
		return true;
	}

	/// Internal method that resolves the value of a variable.
	/// <p>
	/// Most users of this class do not need to call this method. This method is
	/// called automatically by the substitution process.
	/// </p>
	/// <p>
	/// Writers of subclasses can override this method if they need to alter
	/// how each substitution occurs. The method is passed the variable's name
	/// and must return the corresponding value. This implementation uses the
	/// {@link #getVariableResolver()} with the variable's name as the key.
	/// </p>
	/// @param variableName  the name of the variable, not null.
	/// @param buf  the buffer where the substitution is occurring, not null.
	/// @param startPos  the start position of the variable including the prefix, valid.
	/// @param endPos  the end position of the variable including the suffix, valid.
	/// @return the variable's value or <strong>null</strong> if the variable is unknown.
	fn resolve_variable(&self, variable_name: &java::lang::String, buf: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder, start_pos: i32, end_pos: i32) -> java::lang::String {
		/* final */ let resolver: StrLookup<?> = self.get_variable_resolver();
		if resolver == null {
			unimplemented!();
		}
		return resolver.lookup(variable_name);
	}

	/// Sets a flag whether substitution is done in variable names. If set to
	/// <strong>true</strong>, the names of variables can contain other variables which are
	/// processed first before the original variable is evaluated, e.g.
	/// {@code ${jre-${java.version}}}. The default value is <strong>false</strong>.
	/// @param enableSubstitutionInVariables the new value of the flag.
	/// @since 3.0
	pub fn set_enable_substitution_in_variables(&mut self, enable_substitution_in_variables: bool) {
		self.enableSubstitutionInVariables = enable_substitution_in_variables;
	}

	/// Sets the escape character.
	/// If this character is placed before a variable reference in the source
	/// text, this variable will be ignored.
	/// @param escapeCharacter  the escape character (0 for disabling escaping)
	pub fn set_escape_char(&mut self, escape_character: u16) {
		self.escapeChar = escape_character;
	}

	/// Sets a flag controlling whether escapes are preserved during
	/// substitution.  If set to <strong>true</strong>, the escape character is retained
	/// during substitution (e.g. {@code $${this-is-escaped}} remains
	/// {@code $${this-is-escaped}}).  If set to <strong>false</strong>, the escape
	/// character is removed during substitution (e.g.
	/// {@code $${this-is-escaped}} becomes
	/// {@code ${this-is-escaped}}).  The default value is <strong>false</strong>
	/// @param preserveEscapes true if escapes are to be preserved.
	/// @since 3.5
	pub fn set_preserve_escapes(&mut self, preserve_escapes: bool) {
		self.preserveEscapes = preserve_escapes;
	}

	/// Sets the variable default value delimiter to use.
	/// <p>
	/// The variable default value delimiter is the character or characters that delimit the
	/// variable name and the variable default value. This method allows a single character
	/// variable default value delimiter to be easily set.
	/// </p>
	/// @param valueDelimiter  the variable default value delimiter character to use.
	/// @return this, to enable chaining.
	/// @since 3.2
	pub fn set_value_delimiter(&mut self, value_delimiter: u16) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		return self.set_value_delimiter_matcher(&StrMatcher::char_matcher(value_delimiter));
	}

	/// Sets the variable default value delimiter to use.
	/// <p>
	/// The variable default value delimiter is the character or characters that delimit the
	/// variable name and the variable default value. This method allows a string
	/// variable default value delimiter to be easily set.
	/// </p>
	/// <p>
	/// If the {@code valueDelimiter} is null or empty string, then the variable default
	/// value resolution becomes disabled.
	/// </p>
	/// @param valueDelimiter  the variable default value delimiter string to use, may be null or empty.
	/// @return this, to enable chaining.
	/// @since 3.2
	pub fn set_value_delimiter(&mut self, value_delimiter: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		if StringUtils::is_empty(value_delimiter) {
			self.set_value_delimiter_matcher(null);
			return self;
		}
		return self.set_value_delimiter_matcher(&StrMatcher::string_matcher(value_delimiter));
	}

	/// Sets the variable default value delimiter matcher to use.
	/// <p>
	/// The variable default value delimiter is the character or characters that delimit the
	/// variable name and the variable default value. This delimiter is expressed in terms of a matcher
	/// allowing advanced variable default value delimiter matches.
	/// </p>
	/// <p>
	/// If the {@code valueDelimiterMatcher} is null, then the variable default value resolution
	/// becomes disabled.
	/// </p>
	/// @param valueDelimiterMatcher  variable default value delimiter matcher to use, may be null.
	/// @return this, to enable chaining.
	/// @since 3.2
	pub fn set_value_delimiter_matcher(&mut self, value_delimiter_matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		self.valueDelimiterMatcher = value_delimiter_matcher;
		return self;
	}

	/// Sets the variable prefix to use.
	/// <p>
	/// The variable prefix is the character or characters that identify the
	/// start of a variable. This method allows a single character prefix to
	/// be easily set.
	/// </p>
	/// @param prefix  the prefix character to use.
	/// @return this, to enable chaining.
	pub fn set_variable_prefix(&mut self, prefix: u16) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		return self.set_variable_prefix_matcher(&StrMatcher::char_matcher(prefix));
	}

	/// Sets the variable prefix to use.
	/// <p>
	/// The variable prefix is the character or characters that identify the
	/// start of a variable. This method allows a string prefix to be easily set.
	/// </p>
	/// @param prefix  the prefix for variables, not null.
	/// @return this, to enable chaining.
	/// @throws NullPointerException if the prefix is null.
	pub fn set_variable_prefix(&mut self, prefix: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		return self.set_variable_prefix_matcher(&StrMatcher::string_matcher(&Objects::requireNonNull(prefix)));
	}

	/// Sets the variable prefix matcher currently in use.
	/// <p>
	/// The variable prefix is the character or characters that identify the
	/// start of a variable. This prefix is expressed in terms of a matcher
	/// allowing advanced prefix matches.
	/// </p>
	/// @param prefixMatcher  the prefix matcher to use, null ignored.
	/// @return this, to enable chaining.
	/// @throws NullPointerException if the prefix matcher is null.
	pub fn set_variable_prefix_matcher(&mut self, prefix_matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		self.prefixMatcher = Objects::requireNonNull(prefix_matcher, "prefixMatcher");
		return self;
	}

	/// Sets the VariableResolver that is used to lookup variables.
	/// @param variableResolver  the VariableResolver
	pub fn set_variable_resolver(&mut self, variable_resolver: &crate::org::apache::commons::lang3::text::str_lookup::StrLookup) {
		self.variableResolver = variable_resolver;
	}

	/// Sets the variable suffix to use.
	/// <p>
	/// The variable suffix is the character or characters that identify the
	/// end of a variable. This method allows a single character suffix to
	/// be easily set.
	/// </p>
	/// @param suffix  the suffix character to use.
	/// @return this, to enable chaining.
	pub fn set_variable_suffix(&mut self, suffix: u16) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		return self.set_variable_suffix_matcher(&StrMatcher::char_matcher(suffix));
	}

	/// Sets the variable suffix to use.
	/// <p>
	/// The variable suffix is the character or characters that identify the
	/// end of a variable. This method allows a string suffix to be easily set.
	/// </p>
	/// @param suffix  the suffix for variables, not null.
	/// @return this, to enable chaining.
	/// @throws NullPointerException if the suffix is null.
	pub fn set_variable_suffix(&mut self, suffix: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		return self.set_variable_suffix_matcher(&StrMatcher::string_matcher(&Objects::requireNonNull(suffix)));
	}

	/// Sets the variable suffix matcher currently in use.
	/// <p>
	/// The variable suffix is the character or characters that identify the
	/// end of a variable. This suffix is expressed in terms of a matcher
	/// allowing advanced suffix matches.
	/// </p>
	/// @param suffixMatcher  the suffix matcher to use, null ignored.
	/// @return this, to enable chaining.
	/// @throws NullPointerException if the suffix matcher is null.
	pub fn set_variable_suffix_matcher(&mut self, suffix_matcher: &crate::org::apache::commons::lang3::text::str_matcher::StrMatcher) -> crate::org::apache::commons::lang3::text::str_substitutor::StrSubstitutor {
		self.suffixMatcher = Objects::requireNonNull(suffix_matcher);
		return self;
	}

	/// Internal method that substitutes the variables.
	/// <p>
	/// Most users of this class do not need to call this method. This method will
	/// be called automatically by another (public) method.
	/// </p>
	/// <p>
	/// Writers of subclasses can override this method if they need access to
	/// the substitution process at the start or end.
	/// </p>
	/// @param buf  the string builder to substitute into, not null.
	/// @param offset  the start offset within the builder, must be valid.
	/// @param length  the length within the builder to be processed, must be valid.
	/// @return true if altered.
	fn substitute(&self, buf: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder, offset: i32, length: i32) -> bool {
		return self.substitute(buf, offset, length, null) > 0;
	}

	/// Recursive handler for multiple levels of interpolation. This is the main
	/// interpolation method, which resolves the values of all variable references
	/// contained in the passed-in text.
	/// @param buf  the string builder to substitute into, not null.
	/// @param offset  the start offset within the builder, must be valid.
	/// @param length  the length within the builder to be processed, must be valid.
	/// @param priorVariables  the stack keeping track of the replaced variables, may be null.
	/// @return the length change that occurs, unless priorVariables is null when the int
	/// represents a boolean flag as to whether any change occurred.
	fn substitute(&self, buf: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder, offset: i32, length: i32, prior_variables: &mut java::util::List) -> i32 {
		/* final */ let pfx_matcher: StrMatcher = self.get_variable_prefix_matcher();
		/* final */ let suff_matcher: StrMatcher = self.get_variable_suffix_matcher();
		/* final */ let escape: char = self.get_escape_char();
		/* final */ let value_delim_matcher: StrMatcher = self.get_value_delimiter_matcher();
		/* final */ let substitution_in_variables_enabled: bool = self.is_enable_substitution_in_variables();
		/* final */ let top: bool = prior_variables == null;
		let mut altered: bool = false;
		let mut length_change: i32 = 0;
		let mut chars: [char; _] = buf.buffer;
		let mut buf_end: i32 = offset + length;
		let mut pos: i32 = offset;
		while pos < buf_end {
			/* final */ let start_match_len: i32 = pfx_matcher.is_match(chars, pos, offset, buf_end);
			if start_match_len == 0 {
				pos += 1;
			} else // found variable start marker
			if pos > offset && chars[pos - 1] == escape {
				// escaped
				if self.preserve_escapes {
					pos += 1;
					continue;
				}
				buf.delete_char_at(pos - 1)?;
				// in case buffer was altered
				chars = buf.buffer;
				length_change -= 1;
				altered = true;
				buf_end -= 1;
			} else {
				// find suffix
				/* final */ let start_pos: i32 = pos;
				pos += start_match_len;
				let mut end_match_len: i32;
				let mut nested_var_count: i32 = 0;
				while pos < buf_end {
					if substitution_in_variables_enabled && (end_match_len = pfx_matcher.is_match(chars, pos, offset, buf_end)) != 0 {
						// found a nested variable start
						nested_var_count += 1;
						pos += end_match_len;
						continue;
					}
					end_match_len = suff_matcher.is_match(chars, pos, offset, buf_end);
					if end_match_len == 0 {
						pos += 1;
					} else {
						// found variable end marker
						if nested_var_count == 0 {
							let mut var_name_expr: String = String::new(chars, start_pos + start_match_len, pos - start_pos - start_match_len);
							if substitution_in_variables_enabled {
								/* final */ let buf_name: StrBuilder = StrBuilder::new(var_name_expr);
								self.substitute(buf_name, 0, &buf_name.length());
								var_name_expr = buf_name.to_string();
							}
							pos += end_match_len;
							/* final */ let end_pos: i32 = pos;
							let mut var_name: String = var_name_expr;
							let mut var_default_value: String = null;
							if value_delim_matcher != null {
								/* final */ let var_name_expr_chars: [char; _] = var_name_expr.toCharArray();
								let mut value_delimiter_match_len: i32;
								for i in 0..var_name_expr_chars.length {
									// if there's any nested variable when nested variable substitution disabled, then stop resolving name and default value.
									if !substitution_in_variables_enabled && pfx_matcher.is_match(var_name_expr_chars, i, i, var_name_expr_chars.length) != 0 {
										break;
									}
									if (value_delimiter_match_len = value_delim_matcher.is_match(var_name_expr_chars, i)) != 0 {
										var_name = var_name_expr.substring(0, i);
										var_default_value = var_name_expr.substring(i + value_delimiter_match_len);
										break;
									}
								}
							}
							// on the first call initialize priorVariables
							if prior_variables == null {
								prior_variables = ArrayList::new();
								prior_variables.add(String::new(chars, offset, length));
							}
							// handle cyclic substitution
							self.check_cyclic_substitution(var_name, prior_variables)?;
							prior_variables.add(var_name);
							// resolve the variable
							let mut var_value: String = self.resolve_variable(var_name, buf, start_pos, end_pos);
							if var_value == null {
								var_value = var_default_value;
							}
							if var_value != null {
								// recursive replace
								/* final */ let var_len: i32 = var_value.length();
								buf.replace(start_pos, end_pos, var_value)?;
								altered = true;
								let mut change: i32 = self.substitute(buf, start_pos, var_len, prior_variables)?;
								change = change + var_len - (end_pos - start_pos);
								pos += change;
								buf_end += change;
								length_change += change;
								// in case buffer was altered
								chars = buf.buffer;
							}
							// remove variable from the cyclic stack
							prior_variables.remove(prior_variables.size() - 1);
							break;
						}
						nested_var_count -= 1;
						pos += end_match_len;
					}
				}
			}
		}
		if top {
			return if altered { 1 } else { 0 };
		}
		return length_change;
	}
}

pub static DEFAULT_PREFIX: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher = StrMatcher::string_matcher("${");

pub static DEFAULT_SUFFIX: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher = StrMatcher::string_matcher("}");

pub static DEFAULT_VALUE_DELIMITER: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher = StrMatcher::string_matcher(":-");