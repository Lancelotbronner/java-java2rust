use crate::org::apache::commons::lang3::ClassUtils;
use crate::org::apache::commons::lang3::StringUtils;

/// Works with {@link ToStringBuilder} to create a "deep" {@code toString}.
/// But instead a single line like the {@link RecursiveToStringStyle} this creates a multiline String
/// similar to the {@link ToStringStyle#MULTI_LINE_STYLE}.
/// <p>To use this class write code as follows:</p>
/// <pre>
/// public class Job {
/// String title;
/// ...
/// }
/// public class Person {
/// String name;
/// int age;
/// boolean smoker;
/// Job job;
/// ...
/// public String toString() {
/// return new ReflectionToStringBuilder(this, new MultilineRecursiveToStringStyle()).toString();
/// }
/// }
/// </pre>
/// <p>
/// This will produce a toString of the format:<br>
/// {@code Person@7f54[ <br>
/// &nbsp; name=Stephen, <br>
/// &nbsp; age=29, <br>
/// &nbsp; smokealse, <br>
/// &nbsp; job=Job@43cd2[ <br>
/// &nbsp; &nbsp; title=Manager <br>
/// &nbsp;  ] <br>
/// ]
/// }
/// </p>
/// @since 3.4
pub trait MultilineRecursiveToStringStyle: org::apache::commons::lang3::builder::recursive_to_string_style::RecursiveToStringStyle {
	/// Resets the fields responsible for the line breaks and indenting.
	/// Must be invoked after changing the {@link #spaces} value.
	fn reset_indent(&self);
	/// Creates a StringBuilder responsible for the indenting.
	/// @param spaces how far to indent
	/// @return a StringBuilder with {spaces} leading space characters.
	fn spacer(&self, spaces: i32) -> String;
}

pub struct MultilineRecursiveToStringStyle {
	spaces: i32 = 2,
}

impl org::apache::commons::lang3::builder::to_string_style::ToStringStyle for MultilineRecursiveToStringStyle {
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: null, field_name: null, value: null)nullnull
	/// Appends to the {@code toString} the class name.
	/// @param buffer the {@link StringBuffer} to populate.
	/// @param object the {@link Object} whose name to output.
	fn append_class_name(&self, buffer: null, object: null)nullnull
	/// Appends to the {@code toString} the content end.
	/// @param buffer the {@link StringBuffer} to populate.
	fn append_content_end(&self, buffer: null)nullnull
	/// Appends to the {@code toString} the content start.
	/// @param buffer the {@link StringBuffer} to populate.
	fn append_content_start(&self, buffer: null)nullnull
	/// Appends to the {@code toString} an {@link Object} value that has been detected to participate in a cycle. This implementation will print the standard
	/// string value of the value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended
	/// @param value     the value to add to the {@code toString}, not {@code null}.
	/// @since 2.2
	fn append_cyclic_object(&self, buffer: null, field_name: null, value: null)nullnull
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	fn append_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: &[bool]) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.append_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	/// Appends to the {@code toString} the end of data indicator.
	/// @param buffer the {@link StringBuffer} to populate.
	/// @param object the {@link Object} to build a {@code toString} for.
	fn append_end(&self, buffer: null, object: null)nullnull
	/// Appends to the {@code toString} the field end.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	fn append_field_end(&self, buffer: null, field_name: null)nullnull
	/// Appends to the {@code toString} the field separator.
	/// @param buffer the {@link StringBuffer} to populate.
	fn append_field_separator(&self, buffer: null)nullnull
	/// Appends to the {@code toString} the field start.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	fn append_field_start(&self, buffer: null, field_name: null)nullnull
	/// Appends the {@link System#identityHashCode(java.lang.Object)}.
	/// @param buffer the {@link StringBuffer} to populate.
	/// @param object the {@link Object} whose id to output.
	fn append_identity_hash_code(&self, buffer: null, object: null)nullnull
	/// Appends to the {@code toString} an {@link Object}, correctly interpreting its type.
	/// <p>
	/// This method performs the main lookup by Class type to correctly route arrays, {@link Collection}s, {@link Map}s and {@link Objects} to the appropriate
	/// method.
	/// </p>
	/// <p>
	/// Either detail or summary views can be specified.
	/// </p>
	/// <p>
	/// If a cycle is detected, an object will be appended with the {@code Object.toString()} format.
	/// </p>
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}, not {@code null}.
	/// @param detail    output detail or not.
	fn append_internal(&self, buffer: null, field_name: null, value: null, detail: null)nullnull
	/// Appends to the {@code toString} an indicator for {@code null}.
	/// <p>
	/// The default indicator is {@code "<null>"}.
	/// </p>
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	fn append_null_text(&self, buffer: null, field_name: null)nullnull
	/// Appends to the {@code toString} the start of data indicator.
	/// @param buffer the {@link StringBuffer} to populate.
	/// @param object the {@link Object} to build a {@code toString} for.
	fn append_start(&self, buffer: null, object: null)nullnull
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: null, field_name: null, array: null)nullnull
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: null, field_name: null, array: null)nullnull
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: null, field_name: null, array: null)nullnull
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: null, field_name: null, array: null)nullnull
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: null, field_name: null, array: null)nullnull
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: null, field_name: null, array: null)nullnull
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: null, field_name: null, array: null)nullnull
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: null, field_name: null, array: null)nullnull
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: null, field_name: null, array: null)nullnull
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: null, field_name: null, array: null)nullnull
	/// Appends to the {@code toString} a size summary.
	/// <p>
	/// The size summary is used to summarize the contents of {@link Collection}s, {@link Map}s and arrays.
	/// </p>
	/// <p>
	/// The output consists of a prefix, the passed in size and a suffix.
	/// </p>
	/// <p>
	/// The default format is {@code "<size=n>"}.
	/// </p>
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param size      the size to append.
	fn append_summary_size(&self, buffer: null, field_name: null, size: null)nullnull
	/// Appends to the {@code toString} the superclass toString.
	/// <p>
	/// NOTE: It assumes that the toString has been created from the same ToStringStyle.
	/// </p>
	/// <p>
	/// A {@code null} {@code superToString} is ignored.
	/// </p>
	/// @param buffer        the {@link StringBuffer} to populate.
	/// @param superToString the {@code super.toString()}.
	/// @since 2.0
	fn append_super(&self, buffer: null, super_to_string: null)nullnull
	/// Appends to the {@code toString} another toString.
	/// <p>
	/// NOTE: It assumes that the toString has been created from the same ToStringStyle.
	/// </p>
	/// <p>
	/// A {@code null} {@code toString} is ignored.
	/// </p>
	/// @param buffer   the {@link StringBuffer} to populate.
	/// @param toString the additional {@code toString}.
	/// @since 2.0
	fn append_to_string(&self, buffer: null, to_string: null)nullnull
	/// Gets the array end text.
	/// @return the current array end text.
	fn get_array_end(&self)nullnull
	/// Gets the array separator text.
	/// @return the current array separator text.
	fn get_array_separator(&self)nullnull
	/// Gets the array start text.
	/// @return the current array start text.
	fn get_array_start(&self)nullnull
	/// Gets the content end text.
	/// @return the current content end text.
	fn get_content_end(&self)nullnull
	/// Gets the content start text.
	/// @return the current content start text.
	fn get_content_start(&self)nullnull
	/// Gets the field name value separator text.
	/// @return the current field name value separator text.
	fn get_field_name_value_separator(&self)nullnull
	/// Gets the field separator text.
	/// @return the current field separator text.
	fn get_field_separator(&self)nullnull
	/// Gets the text to output when {@code null} found.
	/// @return the current text to output when null found.
	fn get_null_text(&self)nullnull
	/// Gets the short class name for a class.
	/// <p>
	/// The short class name is the class name excluding the package name.
	/// </p>
	/// @param cls the {@link Class} to get the short name of.
	/// @return the short name.
	fn get_short_class_name(&self, cls: null)nullnull
	/// Gets the end text to output when a {@link Collection}, {@link Map} or array size is output.
	/// <p>
	/// This is output after the size value.
	/// </p>
	/// @return the current end of size text.
	fn get_size_end_text(&self)nullnull
	/// Gets the start text to output when a {@link Collection}, {@link Map} or array size is output.
	/// <p>
	/// This is output before the size value.
	/// </p>
	/// @return the current start of size text.
	fn get_size_start_text(&self)nullnull
	/// Gets the end text to output when an {@link Object} is output in summary mode.
	/// <p>
	/// This is output after the size value.
	/// </p>
	/// @return the current end of summary text.
	fn get_summary_object_end_text(&self)nullnull
	/// Gets the start text to output when an {@link Object} is output in summary mode.
	/// <p>
	/// This is output before the size value.
	/// </p>
	/// @return the current start of summary text.
	fn get_summary_object_start_text(&self)nullnull
	/// Gets whether to output array content detail.
	/// @return the current array content detail setting.
	fn is_array_content_detail(&self)nullnull
	/// Gets whether to use full detail when the caller doesn't specify.
	/// @return the current defaultFullDetail flag.
	fn is_default_full_detail(&self)nullnull
	/// Gets whether the field separator should be added at the end of each buffer.
	/// @return fieldSeparatorAtEnd flag.
	/// @since 2.0
	fn is_field_separator_at_end(&self)nullnull
	/// Gets whether the field separator should be added at the start of each buffer.
	/// @return the fieldSeparatorAtStart flag.
	/// @since 2.0
	fn is_field_separator_at_start(&self)nullnull
	/// Is this field to be output in full detail.
	/// <p>
	/// This method converts a detail request into a detail level. The calling code may request full detail ({@code true}), but a subclass might ignore that and
	/// always return {@code false}. The calling code may pass in {@code null} indicating that it doesn't care about the detail level. In this case the default
	/// detail level is used.
	/// </p>
	/// @param fullDetailRequest the detail level requested.
	/// @return whether full detail is to be shown.
	fn is_full_detail(&self, full_detail_request: null)nullnull
	// Setters and getters for the customizable parts of the style
	// These methods are not expected to be overridden, except to make public
	// (They are not public so that immutable subclasses can be written)
	/// Gets whether to use the class name.
	/// @return the current useClassName flag.
	fn is_use_class_name(&self)nullnull
	/// Gets whether to use the field names passed in.
	/// @return the current useFieldNames flag.
	fn is_use_field_names(&self)nullnull
	/// Gets whether to use the identity hash code.
	/// @return the current useIdentityHashCode flag.
	fn is_use_identity_hash_code(&self)nullnull
	/// Gets whether to output short or long class names.
	/// @return the current useShortClassName flag.
	/// @since 2.0
	fn is_use_short_class_name(&self)nullnull
	fn reflection_append_array_detail(&mut self, buffer: &/* Java */ java::lang::StringBuffer /**/, field_name: String, array: ()) {
		self.spaces += self.INDENT;
		self.reset_indent();
		super.reflection_append_array_detail(buffer, field_name, array);
		self.spaces -= self.INDENT;
		self.reset_indent();
	}
	/// Remove the last field separator from the buffer.
	/// @param buffer the {@link StringBuffer} to populate.
	/// @since 2.0
	fn remove_last_field_separator(&self, buffer: null)nullnull
	/// Sets whether to output array content detail.
	/// @param arrayContentDetail the new arrayContentDetail flag.
	fn set_array_content_detail(&mut self, array_content_detail: null)nullnull
	/// Sets the array end text.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param arrayEnd the new array end text.
	fn set_array_end(&mut self, array_end: null)nullnull
	/// Sets the array separator text.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param arraySeparator the new array separator text.
	fn set_array_separator(&mut self, array_separator: null)nullnull
	/// Sets the array start text.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param arrayStart the new array start text.
	fn set_array_start(&mut self, array_start: null)nullnull
	/// Sets the content end text.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param contentEnd the new content end text.
	fn set_content_end(&mut self, content_end: null)nullnull
	/// Sets the content start text.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param contentStart the new content start text.
	fn set_content_start(&mut self, content_start: null)nullnull
	/// Sets whether to use full detail when the caller doesn't specify.
	/// @param defaultFullDetail the new defaultFullDetail flag.
	fn set_default_full_detail(&mut self, default_full_detail: null)nullnull
	/// Sets the field name value separator text.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param fieldNameValueSeparator the new field name value separator text.
	fn set_field_name_value_separator(&mut self, field_name_value_separator: null)nullnull
	/// Sets the field separator text.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param fieldSeparator the new field separator text.
	fn set_field_separator(&mut self, field_separator: null)nullnull
	/// Sets whether the field separator should be added at the end of each buffer.
	/// @param fieldSeparatorAtEnd the fieldSeparatorAtEnd flag.
	/// @since 2.0
	fn set_field_separator_at_end(&mut self, field_separator_at_end: null)nullnull
	/// Sets whether the field separator should be added at the start of each buffer.
	/// @param fieldSeparatorAtStart the fieldSeparatorAtStart flag.
	/// @since 2.0
	fn set_field_separator_at_start(&mut self, field_separator_at_start: null)nullnull
	/// Sets the text to output when {@code null} found.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param nullText the new text to output when null found.
	fn set_null_text(&mut self, null_text: null)nullnull
	/// Sets the end text to output when a {@link Collection}, {@link Map} or array size is output.
	/// <p>
	/// This is output after the size value.
	/// </p>
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param sizeEndText the new end of size text.
	fn set_size_end_text(&mut self, size_end_text: null)nullnull
	/// Sets the start text to output when a {@link Collection}, {@link Map} or array size is output.
	/// <p>
	/// This is output before the size value.
	/// </p>
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param sizeStartText the new start of size text.
	fn set_size_start_text(&mut self, size_start_text: null)nullnull
	/// Sets the end text to output when an {@link Object} is output in summary mode.
	/// <p>
	/// This is output after the size value.
	/// </p>
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param summaryObjectEndText the new end of summary text.
	fn set_summary_object_end_text(&mut self, summary_object_end_text: null)nullnull
	/// Sets the start text to output when an {@link Object} is output in summary mode.
	/// <p>
	/// This is output before the size value.
	/// </p>
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param summaryObjectStartText the new start of summary text.
	fn set_summary_object_start_text(&mut self, summary_object_start_text: null)nullnull
	/// Sets whether to use the class name.
	/// @param useClassName the new useClassName flag.
	fn set_use_class_name(&mut self, use_class_name: null)nullnull
	/// Sets whether to use the field names passed in.
	/// @param useFieldNames the new useFieldNames flag.
	fn set_use_field_names(&mut self, use_field_names: null)nullnull
	/// Sets whether to use the identity hash code.
	/// @param useIdentityHashCode the new useIdentityHashCode flag.
	fn set_use_identity_hash_code(&mut self, use_identity_hash_code: null)nullnull
	/// Sets whether to output short or long class names.
	/// @param useShortClassName the new useShortClassName flag.
	/// @since 2.0
	fn set_use_short_class_name(&mut self, use_short_class_name: null)nullnull
}

impl org::apache::commons::lang3::builder::recursive_to_string_style::RecursiveToStringStyle for MultilineRecursiveToStringStyle {
	/// Returns whether or not to recursively format the given {@link Class}.
	/// By default, this method always returns {@code true}, but may be overwritten by
	/// subclasses to filter specific classes.
	/// @param clazz
	/// The class to test.
	/// @return Whether or not to recursively format the given {@link Class}.
	fn accept(&self, clazz: null)nullnull
}

impl org::apache::commons::lang3::builder::multiline_recursive_to_string_style::MultilineRecursiveToStringStyle for MultilineRecursiveToStringStyle {
	/// Resets the fields responsible for the line breaks and indenting.
	/// Must be invoked after changing the {@link #spaces} value.
	fn reset_indent(&self) {
		self.set_array_start(format!("{{a0 = System::lineSeparator()}{a1 = self.spacer(self.spaces)}"));
		self.set_array_separator(format!(",{a0 = System::lineSeparator()}{a1 = self.spacer(self.spaces)}"));
		self.set_array_end(format!("{a0 = System::lineSeparator()}{a1 = self.spacer(self.spaces - self.INDENT)}}"));
		self.set_content_start(format!("[{a0 = System::lineSeparator()}{a1 = self.spacer(self.spaces)}"));
		self.set_field_separator(format!(",{a0 = System::lineSeparator()}{a1 = self.spacer(self.spaces)}"));
		self.set_content_end(format!("{a0 = System::lineSeparator()}{a1 = self.spacer(self.spaces - self.INDENT)}]"));
	}
	/// Creates a StringBuilder responsible for the indenting.
	/// @param spaces how far to indent
	/// @return a StringBuilder with {spaces} leading space characters.
	fn spacer(&self, spaces: i32) -> String { StringUtils::repeat(' ', spaces) }
}

impl MultilineRecursiveToStringStyle {
	static serialVersionUID: i64 = 1;

	static INDENT: i32 = 2;

	pub fn new() -> org::apache::commons::lang3::builder::multiline_recursive_to_string_style::MultilineRecursiveToStringStyle {
		self.reset_indent();
	}
}

impl /* Java */ java::io::Serializable /**/ for MultilineRecursiveToStringStyle {}