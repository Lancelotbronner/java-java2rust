use java::io::Serializable;
use java::lang::reflect::Array;
use java::util::Collection;
use java::util::Map;
use java::util::Map::Entry;
use java::util::Objects;
use java::util::WeakHashMap;
use crate::org::apache::commons::lang3::class_utils::ClassUtils;
use crate::org::apache::commons::lang3::object_utils::ObjectUtils;
use crate::org::apache::commons::lang3::string_escape_utils::StringEscapeUtils;
use crate::org::apache::commons::lang3::string_utils::StringUtils;
use crate::org::apache::commons::lang3::strings::Strings;

/// Controls {@link String} formatting for {@link ToStringBuilder}. The main public interface is always via {@link ToStringBuilder}.
/// <p>
/// These classes are intended to be used as <em>singletons</em>. There is no need to instantiate a new style each time. A program will generally use one of the
/// predefined constants on this class. Alternatively, the {@link StandardToStringStyle} class can be used to set the individual settings. Thus most styles can
/// be achieved without subclassing.
/// </p>
/// <p>
/// If required, a subclass can override as many or as few of the methods as it requires. Each object type (from {@code boolean} to {@code long} to
/// {@link Object} to {@code int[]}) has its own methods to output it. Most have two versions, detail and summary.
/// <p>
/// For example, the detail version of the array based methods will output the whole array, whereas the summary method will just output the array length.
/// </p>
/// <p>
/// If you want to format the output of certain objects, such as dates, you must create a subclass and override a method.
/// </p>
/// <pre>
/// public class MyStyle extends ToStringStyle {
/// protected void appendDetail(StringBuffer buffer, String fieldName, Object value) {
/// if (value instanceof Date) {
/// value = new SimpleDateFormat("yyyy-MM-dd").format(value);
/// }
/// buffer.append(value);
/// }
/// }
/// </pre>
/// @since 1.0
pub struct ToStringStyle {
	use_field_names: bool,
	use_class_name: bool,
	use_short_class_name: bool,
	use_identity_hash_code: bool,
	content_start: java::lang::String,
	content_end: java::lang::String,
	field_name_value_separator: java::lang::String,
	field_separator_at_start: bool,
	field_separator_at_end: bool,
	field_separator: java::lang::String,
	array_start: java::lang::String,
	array_separator: java::lang::String,
	array_content_detail: bool,
	array_end: java::lang::String,
	default_full_detail: bool,
	null_text: java::lang::String,
	size_start_text: java::lang::String,
	size_end_text: java::lang::String,
	summary_object_start_text: java::lang::String,
	summary_object_end_text: java::lang::String,
}

impl ToStringStyle {
	const serialVersionUID: i64 = -2587890625525655916;

	/*
	     * Note that objects of this class are generally shared between threads, so an instance variable would not be suitable here.
	     *
	     * In normal use the registry should always be left empty, because the caller should call toString() which will clean up.
	     *
	     * See LANG-792
	     */
	/// Gets the registry of objects being traversed by the {@code reflectionToString} methods in the current thread.
	/// @return Set the registry of objects being traversed.
	pub fn get_registry() -> java::util::Map {
		return crate::org::apache::commons::lang3::builder::to_string_style::REGISTRY.get();
	}

	/// Tests whether the registry contains the given object. Used by the reflection methods to avoid infinite loops.
	/// @param value The object to lookup in the registry.
	/// @return boolean {@code true} if the registry contains the given object.
	fn is_registered(value: &java::lang::Object) -> bool {
		return crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::get_registry().containsKey(value);
	}

	/// Registers the given object. Used by the reflection methods to avoid infinite loops.
	/// @param value The object to register.
	fn register(value: &java::lang::Object) {
		if value != null {
			crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::get_registry().put(value, null);
		}
	}

	/// Unregisters the given object.
	/// <p>
	/// Used by the reflection methods to avoid infinite loops.
	/// </p>
	/// @param value The object to unregister.
	fn unregister(value: &java::lang::Object) {
		if value != null {
			/* final */ let m: Map = crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::get_registry();
			m.remove(value);
			if m.isEmpty() {
				crate::org::apache::commons::lang3::builder::to_string_style::REGISTRY.remove();
			}
		}
	}

	fn new() -> crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle {
		let mut self_ = ToStringStyle {
			use_field_names: true,
			use_class_name: true,
			use_short_class_name: false,
			use_identity_hash_code: true,
			content_start: "[",
			content_end: "]",
			field_name_value_separator: "=",
			field_separator_at_start: false,
			field_separator_at_end: false,
			field_separator: ",",
			array_start: "{",
			array_separator: ",",
			array_content_detail: true,
			array_end: "}",
			default_full_detail: true,
			null_text: "<null>",
			size_start_text: "<size=",
			size_end_text: ">",
			summary_object_start_text: "<",
			summary_object_end_text: ">",
		};
		self_
	}

	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} a {@code boolean} array.
	/// @param buffer     the {@link StringBuffer} to populate.
	/// @param fieldName  the field name.
	/// @param array      the array to add to the toString.
	/// @param fullDetail {@code true} for detail, {@code false} for summary info, {@code null} for style decides.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[bool], full_detail: &java::lang::Boolean) {
		self.append_field_start(buffer, field_name);
		if array == null {
			self.append_null_text(buffer, field_name);
		} else if self.is_full_detail(full_detail) {
			self.append_detail(buffer, field_name, array);
		} else {
			self.append_summary(buffer, field_name, array);
		}
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} a {@code byte} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: i8) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} a {@code byte} array.
	/// @param buffer     the {@link StringBuffer} to populate.
	/// @param fieldName  the field name.
	/// @param array      the array to add to the {@code toString}.
	/// @param fullDetail {@code true} for detail, {@code false} for summary info, {@code null} for style decides.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i8], full_detail: &java::lang::Boolean) {
		self.append_field_start(buffer, field_name);
		if array == null {
			self.append_null_text(buffer, field_name);
		} else if self.is_full_detail(full_detail) {
			self.append_detail(buffer, field_name, array);
		} else {
			self.append_summary(buffer, field_name, array);
		}
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} a {@code char} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: u16) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} a {@code char} array.
	/// @param buffer     the {@link StringBuffer} to populate.
	/// @param fieldName  the field name.
	/// @param array      the array to add to the {@code toString}.
	/// @param fullDetail {@code true} for detail, {@code false} for summary info, {@code null} for style decides.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[u16], full_detail: &java::lang::Boolean) {
		self.append_field_start(buffer, field_name);
		if array == null {
			self.append_null_text(buffer, field_name);
		} else if self.is_full_detail(full_detail) {
			self.append_detail(buffer, field_name, array);
		} else {
			self.append_summary(buffer, field_name, array);
		}
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} a {@code double} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: f64) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} a {@code double} array.
	/// @param buffer     the {@link StringBuffer} to populate.
	/// @param fieldName  the field name.
	/// @param array      the array to add to the toString.
	/// @param fullDetail {@code true} for detail, {@code false} for summary info, {@code null} for style decides.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[f64], full_detail: &java::lang::Boolean) {
		self.append_field_start(buffer, field_name);
		if array == null {
			self.append_null_text(buffer, field_name);
		} else if self.is_full_detail(full_detail) {
			self.append_detail(buffer, field_name, array);
		} else {
			self.append_summary(buffer, field_name, array);
		}
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} a {@code float} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: f32) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} a {@code float} array.
	/// @param buffer     the {@link StringBuffer} to populate.
	/// @param fieldName  the field name.
	/// @param array      the array to add to the toString.
	/// @param fullDetail {@code true} for detail, {@code false} for summary info, {@code null} for style decides.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[f32], full_detail: &java::lang::Boolean) {
		self.append_field_start(buffer, field_name);
		if array == null {
			self.append_null_text(buffer, field_name);
		} else if self.is_full_detail(full_detail) {
			self.append_detail(buffer, field_name, array);
		} else {
			self.append_summary(buffer, field_name, array);
		}
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} an {@code int} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: i32) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} an {@code int} array.
	/// @param buffer     the {@link StringBuffer} to populate.
	/// @param fieldName  the field name.
	/// @param array      the array to add to the {@code toString}.
	/// @param fullDetail {@code true} for detail, {@code false} for summary info, {@code null} for style decides.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i32], full_detail: &java::lang::Boolean) {
		self.append_field_start(buffer, field_name);
		if array == null {
			self.append_null_text(buffer, field_name);
		} else if self.is_full_detail(full_detail) {
			self.append_detail(buffer, field_name, array);
		} else {
			self.append_summary(buffer, field_name, array);
		}
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} a {@code long} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: i64) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} a {@code long} array.
	/// @param buffer     the {@link StringBuffer} to populate.
	/// @param fieldName  the field name.
	/// @param array      the array to add to the {@code toString}.
	/// @param fullDetail {@code true} for detail, {@code false} for summary info, {@code null} for style decides.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i64], full_detail: &java::lang::Boolean) {
		self.append_field_start(buffer, field_name);
		if array == null {
			self.append_null_text(buffer, field_name);
		} else if self.is_full_detail(full_detail) {
			self.append_detail(buffer, field_name, array);
		} else {
			self.append_summary(buffer, field_name, array);
		}
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} an {@link Object} value, printing the full {@code toString} of the {@link Object} passed in.
	/// @param buffer     the {@link StringBuffer} to populate.
	/// @param fieldName  the field name.
	/// @param value      the value to add to the {@code toString}.
	/// @param fullDetail {@code true} for detail, {@code false} for summary info, {@code null} for style decides.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: &java::lang::Object, full_detail: &java::lang::Boolean) {
		self.append_field_start(buffer, field_name);
		if value == null {
			self.append_null_text(buffer, field_name);
		} else {
			self.append_internal(buffer, field_name, value, &self.is_full_detail(full_detail));
		}
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} an {@link Object} array.
	/// @param buffer     the {@link StringBuffer} to populate.
	/// @param fieldName  the field name.
	/// @param array      the array to add to the toString.
	/// @param fullDetail {@code true} for detail, {@code false} for summary info, {@code null} for style decides.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[java::lang::Object], full_detail: &java::lang::Boolean) {
		self.append_field_start(buffer, field_name);
		if array == null {
			self.append_null_text(buffer, field_name);
		} else if self.is_full_detail(full_detail) {
			self.append_detail(buffer, field_name, array);
		} else {
			self.append_summary(buffer, field_name, array);
		}
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} a {@code short} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: i16) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} a {@code short} array.
	/// @param buffer     the {@link StringBuffer} to populate.
	/// @param fieldName  the field name.
	/// @param array      the array to add to the {@code toString}.
	/// @param fullDetail {@code true} for detail, {@code false} for summary info, {@code null} for style decides.
	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i16], full_detail: &java::lang::Boolean) {
		self.append_field_start(buffer, field_name);
		if array == null {
			self.append_null_text(buffer, field_name);
		} else if self.is_full_detail(full_detail) {
			self.append_detail(buffer, field_name, array);
		} else {
			self.append_summary(buffer, field_name, array);
		}
		self.append_field_end(buffer, field_name);
	}

	/// Appends to the {@code toString} the class name.
	/// @param buffer the {@link StringBuffer} to populate.
	/// @param object the {@link Object} whose name to output.
	fn append_class_name(&self, buffer: &java::lang::StringBuffer, object: &java::lang::Object) {
		if self.is_use_class_name() && object != null {
			crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::register(object);
			if self.is_use_short_class_name() {
				buffer.append(&self.get_short_class_name(&object.getClass()));
			} else {
				buffer.append(&object.getClass().getName());
			}
		}
	}

	/// Appends to the {@code toString} the content end.
	/// @param buffer the {@link StringBuffer} to populate.
	fn append_content_end(&self, buffer: &java::lang::StringBuffer) {
		buffer.append(&self.get_content_end());
	}

	/// Appends to the {@code toString} the content start.
	/// @param buffer the {@link StringBuffer} to populate.
	fn append_content_start(&self, buffer: &java::lang::StringBuffer) {
		buffer.append(&self.get_content_start());
	}

	/// Appends to the {@code toString} an {@link Object} value that has been detected to participate in a cycle. This implementation will print the standard
	/// string value of the value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended
	/// @param value     the value to add to the {@code toString}, not {@code null}.
	/// @since 2.2
	fn append_cyclic_object(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: &java::lang::Object) {
		ObjectUtils::identity_to_string(buffer, value);
	}

	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		buffer.append(value);
	}

	/// Appends to the {@code toString} the detail of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[bool]) {
		buffer.append(&self.get_array_start());
		for i in 0..array.length {
			if i > 0 {
				buffer.append(&self.get_array_separator());
			}
			self.append_detail(buffer, field_name, array[i]);
		}
		buffer.append(&self.get_array_end());
	}

	/// Appends to the {@code toString} a {@code byte} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: i8) {
		buffer.append(value);
	}

	/// Appends to the {@code toString} the detail of a {@code byte} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i8]) {
		buffer.append(&self.get_array_start());
		for i in 0..array.length {
			if i > 0 {
				buffer.append(&self.get_array_separator());
			}
			self.append_detail(buffer, field_name, array[i]);
		}
		buffer.append(&self.get_array_end());
	}

	/// Appends to the {@code toString} a {@code char} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: u16) {
		buffer.append(value);
	}

	/// Appends to the {@code toString} the detail of a {@code char} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[u16]) {
		buffer.append(&self.get_array_start());
		for i in 0..array.length {
			if i > 0 {
				buffer.append(&self.get_array_separator());
			}
			self.append_detail(buffer, field_name, array[i]);
		}
		buffer.append(&self.get_array_end());
	}

	/// Appends to the {@code toString} a {@link Collection}.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param coll      the {@link Collection} to add to the {@code toString}, not {@code null}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, coll: &java::util::Collection) {
		buffer.append(coll);
	}

	/// Appends to the {@code toString} a {@code double} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: f64) {
		buffer.append(value);
	}

	/// Appends to the {@code toString} the detail of a {@code double} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[f64]) {
		buffer.append(&self.get_array_start());
		for i in 0..array.length {
			if i > 0 {
				buffer.append(&self.get_array_separator());
			}
			self.append_detail(buffer, field_name, array[i]);
		}
		buffer.append(&self.get_array_end());
	}

	/// Appends to the {@code toString} a {@code float} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: f32) {
		buffer.append(value);
	}

	/// Appends to the {@code toString} the detail of a {@code float} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[f32]) {
		buffer.append(&self.get_array_start());
		for i in 0..array.length {
			if i > 0 {
				buffer.append(&self.get_array_separator());
			}
			self.append_detail(buffer, field_name, array[i]);
		}
		buffer.append(&self.get_array_end());
	}

	/// Appends to the {@code toString} an {@code int} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: i32) {
		buffer.append(value);
	}

	/// Appends to the {@code toString} the detail of an {@link Object} array item.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param i         the array item index to add.
	/// @param item      the array item to add.
	/// @since 3.11
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, i: i32, item: &java::lang::Object) {
		if i > 0 {
			buffer.append(&self.get_array_separator());
		}
		if item == null {
			self.append_null_text(buffer, field_name);
		} else {
			self.append_internal(buffer, field_name, item, &self.is_array_content_detail());
		}
	}

	/// Appends to the {@code toString} the detail of an {@code int} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i32]) {
		buffer.append(&self.get_array_start());
		for i in 0..array.length {
			if i > 0 {
				buffer.append(&self.get_array_separator());
			}
			self.append_detail(buffer, field_name, array[i]);
		}
		buffer.append(&self.get_array_end());
	}

	/// Appends to the {@code toString} a {@code long} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: i64) {
		buffer.append(value);
	}

	/// Appends to the {@code toString} the detail of a {@code long} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i64]) {
		buffer.append(&self.get_array_start());
		for i in 0..array.length {
			if i > 0 {
				buffer.append(&self.get_array_separator());
			}
			self.append_detail(buffer, field_name, array[i]);
		}
		buffer.append(&self.get_array_end());
	}

	/// Appends to the {@code toString} a {@link Map}.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param map       the {@link Map} to add to the {@code toString}, not {@code null}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, map: &java::util::Map) {
		buffer.append(map);
	}

	/// Appends to the {@code toString} an {@link Object} value, printing the full detail of the {@link Object}.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}, not {@code null}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: &java::lang::Object) {
		buffer.append(value);
	}

	/// Appends to the {@code toString} the detail of an {@link Object} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[java::lang::Object]) {
		buffer.append(&self.get_array_start());
		for i in 0..array.length {
			self.append_detail(buffer, field_name, i, array[i]);
		}
		buffer.append(&self.get_array_end());
	}

	/// Appends to the {@code toString} a {@code short} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: i16) {
		buffer.append(value);
	}

	/// Appends to the {@code toString} the detail of a {@code short} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i16]) {
		buffer.append(&self.get_array_start());
		for i in 0..array.length {
			if i > 0 {
				buffer.append(&self.get_array_separator());
			}
			self.append_detail(buffer, field_name, array[i]);
		}
		buffer.append(&self.get_array_end());
	}

	/// Appends to the {@code toString} the end of data indicator.
	/// @param buffer the {@link StringBuffer} to populate.
	/// @param object the {@link Object} to build a {@code toString} for.
	pub fn append_end(&self, buffer: &java::lang::StringBuffer, object: &java::lang::Object) {
		if !self.is_field_separator_at_end() {
			self.remove_last_field_separator(buffer);
		}
		self.append_content_end(buffer);
		crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::unregister(object);
	}

	/// Appends to the {@code toString} the field end.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	fn append_field_end(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String) {
		self.append_field_separator(buffer);
	}

	/// Appends to the {@code toString} the field separator.
	/// @param buffer the {@link StringBuffer} to populate.
	fn append_field_separator(&self, buffer: &java::lang::StringBuffer) {
		buffer.append(&self.get_field_separator());
	}

	/// Appends to the {@code toString} the field start.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	fn append_field_start(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String) {
		if self.is_use_field_names() && field_name != null {
			buffer.append(field_name);
			buffer.append(&self.get_field_name_value_separator());
		}
	}

	/// Appends the {@link System#identityHashCode(java.lang.Object)}.
	/// @param buffer the {@link StringBuffer} to populate.
	/// @param object the {@link Object} whose id to output.
	fn append_identity_hash_code(&self, buffer: &java::lang::StringBuffer, object: &java::lang::Object) {
		if self.is_use_identity_hash_code() && object != null {
			crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::register(object);
			buffer.append('@');
			buffer.append(&ObjectUtils::identity_hash_code_hex(object));
		}
	}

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
	fn append_internal(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: &java::lang::Object, detail: bool) {
		if crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::is_registered(value) && !(java::lang::instance_of::<Number>(value) || java::lang::instance_of::<Boolean>(value) || java::lang::instance_of::<Character>(value)) {
			self.append_cyclic_object(buffer, field_name, value);
			return;
		}
		crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::register(value);
		let r0 = 'try0: {
			if java::lang::instance_of::<Collection>(value) {
				if detail {
					self.append_detail(buffer, field_name, value as Collection);
				} else {
					self.append_summary_size(buffer, field_name, &(value as Collection).size());
				}
			} else if java::lang::instance_of::<Map>(value) {
				if detail {
					self.append_detail(buffer, field_name, value as Map);
				} else {
					self.append_summary_size(buffer, field_name, &(value as Map).size());
				}
			} else if java::lang::instance_of::<[i64; _]>(value) {
				if detail {
					self.append_detail(buffer, field_name, value as [i64; _]);
				} else {
					self.append_summary(buffer, field_name, value as [i64; _]);
				}
			} else if java::lang::instance_of::<[i32; _]>(value) {
				if detail {
					self.append_detail(buffer, field_name, value as [i32; _]);
				} else {
					self.append_summary(buffer, field_name, value as [i32; _]);
				}
			} else if java::lang::instance_of::<[i16; _]>(value) {
				if detail {
					self.append_detail(buffer, field_name, value as [i16; _]);
				} else {
					self.append_summary(buffer, field_name, value as [i16; _]);
				}
			} else if java::lang::instance_of::<[i8; _]>(value) {
				if detail {
					self.append_detail(buffer, field_name, value as [i8; _]);
				} else {
					self.append_summary(buffer, field_name, value as [i8; _]);
				}
			} else if java::lang::instance_of::<[char; _]>(value) {
				if detail {
					self.append_detail(buffer, field_name, value as [char; _]);
				} else {
					self.append_summary(buffer, field_name, value as [char; _]);
				}
			} else if java::lang::instance_of::<[f64; _]>(value) {
				if detail {
					self.append_detail(buffer, field_name, value as [f64; _]);
				} else {
					self.append_summary(buffer, field_name, value as [f64; _]);
				}
			} else if java::lang::instance_of::<[f32; _]>(value) {
				if detail {
					self.append_detail(buffer, field_name, value as [f32; _]);
				} else {
					self.append_summary(buffer, field_name, value as [f32; _]);
				}
			} else if java::lang::instance_of::<[bool; _]>(value) {
				if detail {
					self.append_detail(buffer, field_name, value as [bool; _]);
				} else {
					self.append_summary(buffer, field_name, value as [bool; _]);
				}
			} else if ObjectUtils::is_array(value) {
				if detail {
					self.append_detail(buffer, field_name, value as [Object; _]);
				} else {
					self.append_summary(buffer, field_name, value as [Object; _]);
				}
			} else if detail {
				self.append_detail(buffer, field_name, value);
			} else {
				self.append_summary(buffer, field_name, value);
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) => (),
			Ok(_) => (),
		}
		crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::unregister(value);

	}

	/// Appends to the {@code toString} an indicator for {@code null}.
	/// <p>
	/// The default indicator is {@code "<null>"}.
	/// </p>
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	fn append_null_text(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String) {
		buffer.append(&self.get_null_text());
	}

	/// Appends to the {@code toString} the start of data indicator.
	/// @param buffer the {@link StringBuffer} to populate.
	/// @param object the {@link Object} to build a {@code toString} for.
	pub fn append_start(&self, buffer: &java::lang::StringBuffer, object: &java::lang::Object) {
		if object != null {
			self.append_class_name(buffer, object);
			self.append_identity_hash_code(buffer, object);
			self.append_content_start(buffer);
			if self.is_field_separator_at_start() {
				self.append_field_separator(buffer);
			}
		}
	}

	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[bool]) {
		self.append_summary_size(buffer, field_name, array.length);
	}

	/// Appends to the {@code toString} a summary of a {@code byte} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i8]) {
		self.append_summary_size(buffer, field_name, array.length);
	}

	/// Appends to the {@code toString} a summary of a {@code char} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[u16]) {
		self.append_summary_size(buffer, field_name, array.length);
	}

	/// Appends to the {@code toString} a summary of a {@code double} array.
	/// @param buffer    the {@link StringBuffer} to populate
	/// @param fieldName the field name, typically not used as already appended
	/// @param array     the array to add to the {@code toString}, not {@code null}
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[f64]) {
		self.append_summary_size(buffer, field_name, array.length);
	}

	/// Appends to the {@code toString} a summary of a {@code float} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[f32]) {
		self.append_summary_size(buffer, field_name, array.length);
	}

	/// Appends to the {@code toString} a summary of an {@code int} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i32]) {
		self.append_summary_size(buffer, field_name, array.length);
	}

	/// Appends to the {@code toString} a summary of a {@code long} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i64]) {
		self.append_summary_size(buffer, field_name, array.length);
	}

	/// Appends to the {@code toString} an {@link Object} value, printing a summary of the {@link Object}.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: &java::lang::Object) {
		buffer.append(&self.get_summary_object_start_text());
		buffer.append(&self.get_short_class_name(&value.getClass()));
		buffer.append(&self.get_summary_object_end_text());
	}

	/// Appends to the {@code toString} a summary of an {@link Object} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[java::lang::Object]) {
		self.append_summary_size(buffer, field_name, array.length);
	}

	/// Appends to the {@code toString} a summary of a {@code short} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i16]) {
		self.append_summary_size(buffer, field_name, array.length);
	}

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
	fn append_summary_size(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, size: i32) {
		buffer.append(&self.get_size_start_text());
		buffer.append(size);
		buffer.append(&self.get_size_end_text());
	}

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
	pub fn append_super(&self, buffer: &java::lang::StringBuffer, super_to_string: &java::lang::String) {
		self.append_to_string(buffer, super_to_string);
	}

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
	pub fn append_to_string(&self, buffer: &java::lang::StringBuffer, to_string: &java::lang::String) {
		if to_string != null {
			/* final */ let pos1: i32 = to_string.indexOf(&self.get_content_start()) + self.get_content_start().length();
			/* final */ let pos2: i32 = to_string.lastIndexOf(&self.get_content_end());
			if pos1 != pos2 && pos1 >= 0 && pos2 >= 0 {
				if self.is_field_separator_at_start() {
					self.remove_last_field_separator(buffer);
				}
				buffer.append(to_string, pos1, pos2);
				self.append_field_separator(buffer);
			}
		}
	}

	/// Gets the array end text.
	/// @return the current array end text.
	fn get_array_end(&self) -> java::lang::String {
		return self.array_end;
	}

	/// Gets the array separator text.
	/// @return the current array separator text.
	fn get_array_separator(&self) -> java::lang::String {
		return self.array_separator;
	}

	/// Gets the array start text.
	/// @return the current array start text.
	fn get_array_start(&self) -> java::lang::String {
		return self.array_start;
	}

	/// Gets the content end text.
	/// @return the current content end text.
	fn get_content_end(&self) -> java::lang::String {
		return self.content_end;
	}

	/// Gets the content start text.
	/// @return the current content start text.
	fn get_content_start(&self) -> java::lang::String {
		return self.content_start;
	}

	/// Gets the field name value separator text.
	/// @return the current field name value separator text.
	fn get_field_name_value_separator(&self) -> java::lang::String {
		return self.field_name_value_separator;
	}

	/// Gets the field separator text.
	/// @return the current field separator text.
	fn get_field_separator(&self) -> java::lang::String {
		return self.field_separator;
	}

	/// Gets the text to output when {@code null} found.
	/// @return the current text to output when null found.
	fn get_null_text(&self) -> java::lang::String {
		return self.null_text;
	}

	/// Gets the short class name for a class.
	/// <p>
	/// The short class name is the class name excluding the package name.
	/// </p>
	/// @param cls the {@link Class} to get the short name of.
	/// @return the short name.
	fn get_short_class_name(&self, cls: &java::lang::Class) -> java::lang::String {
		return ClassUtils::get_short_class_name(cls);
	}

	/// Gets the end text to output when a {@link Collection}, {@link Map} or array size is output.
	/// <p>
	/// This is output after the size value.
	/// </p>
	/// @return the current end of size text.
	fn get_size_end_text(&self) -> java::lang::String {
		return self.size_end_text;
	}

	/// Gets the start text to output when a {@link Collection}, {@link Map} or array size is output.
	/// <p>
	/// This is output before the size value.
	/// </p>
	/// @return the current start of size text.
	fn get_size_start_text(&self) -> java::lang::String {
		return self.size_start_text;
	}

	/// Gets the end text to output when an {@link Object} is output in summary mode.
	/// <p>
	/// This is output after the size value.
	/// </p>
	/// @return the current end of summary text.
	fn get_summary_object_end_text(&self) -> java::lang::String {
		return self.summary_object_end_text;
	}

	/// Gets the start text to output when an {@link Object} is output in summary mode.
	/// <p>
	/// This is output before the size value.
	/// </p>
	/// @return the current start of summary text.
	fn get_summary_object_start_text(&self) -> java::lang::String {
		return self.summary_object_start_text;
	}

	/// Gets whether to output array content detail.
	/// @return the current array content detail setting.
	fn is_array_content_detail(&self) -> bool {
		return self.array_content_detail;
	}

	/// Gets whether to use full detail when the caller doesn't specify.
	/// @return the current defaultFullDetail flag.
	fn is_default_full_detail(&self) -> bool {
		return self.default_full_detail;
	}

	/// Gets whether the field separator should be added at the end of each buffer.
	/// @return fieldSeparatorAtEnd flag.
	/// @since 2.0
	fn is_field_separator_at_end(&self) -> bool {
		return self.field_separator_at_end;
	}

	/// Gets whether the field separator should be added at the start of each buffer.
	/// @return the fieldSeparatorAtStart flag.
	/// @since 2.0
	fn is_field_separator_at_start(&self) -> bool {
		return self.field_separator_at_start;
	}

	/// Is this field to be output in full detail.
	/// <p>
	/// This method converts a detail request into a detail level. The calling code may request full detail ({@code true}), but a subclass might ignore that and
	/// always return {@code false}. The calling code may pass in {@code null} indicating that it doesn't care about the detail level. In this case the default
	/// detail level is used.
	/// </p>
	/// @param fullDetailRequest the detail level requested.
	/// @return whether full detail is to be shown.
	fn is_full_detail(&self, full_detail_request: &java::lang::Boolean) -> bool {
		if full_detail_request == null {
			return self.is_default_full_detail();
		}
		return full_detail_request.booleanValue();
	}

	// Setters and getters for the customizable parts of the style
	// These methods are not expected to be overridden, except to make public
	// (They are not public so that immutable subclasses can be written)
	/// Gets whether to use the class name.
	/// @return the current useClassName flag.
	fn is_use_class_name(&self) -> bool {
		return self.use_class_name;
	}

	/// Gets whether to use the field names passed in.
	/// @return the current useFieldNames flag.
	fn is_use_field_names(&self) -> bool {
		return self.use_field_names;
	}

	/// Gets whether to use the identity hash code.
	/// @return the current useIdentityHashCode flag.
	fn is_use_identity_hash_code(&self) -> bool {
		return self.use_identity_hash_code;
	}

	/// Gets whether to output short or long class names.
	/// @return the current useShortClassName flag.
	/// @since 2.0
	fn is_use_short_class_name(&self) -> bool {
		return self.use_short_class_name;
	}

	/// Appends to the {@code toString} the detail of an array type.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	/// @since 2.0
	fn reflection_append_array_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &java::lang::Object) {
		buffer.append(&self.get_array_start());
		/* final */ let length: i32 = Array::getLength(array);
		for i in 0..length {
			self.append_detail(buffer, field_name, i, &Array::get(array, i));
		}
		buffer.append(&self.get_array_end());
	}

	/// Remove the last field separator from the buffer.
	/// @param buffer the {@link StringBuffer} to populate.
	/// @since 2.0
	fn remove_last_field_separator(&self, buffer: &java::lang::StringBuffer) {
		if crate::org::apache::commons::lang3::strings::CS.ends_with(buffer, &self.get_field_separator()) {
			buffer.setLength(buffer.length() - self.get_field_separator().length());
		}
	}

	/// Sets whether to output array content detail.
	/// @param arrayContentDetail the new arrayContentDetail flag.
	fn set_array_content_detail(&mut self, array_content_detail: bool) {
		self.arrayContentDetail = array_content_detail;
	}

	/// Sets the array end text.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param arrayEnd the new array end text.
	fn set_array_end(&mut self, array_end: &java::lang::String) {
		self.arrayEnd = ObjectUtils::to_string(array_end);
	}

	/// Sets the array separator text.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param arraySeparator the new array separator text.
	fn set_array_separator(&mut self, array_separator: &java::lang::String) {
		self.arraySeparator = ObjectUtils::to_string(array_separator);
	}

	/// Sets the array start text.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param arrayStart the new array start text.
	fn set_array_start(&mut self, array_start: &java::lang::String) {
		self.arrayStart = ObjectUtils::to_string(array_start);
	}

	/// Sets the content end text.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param contentEnd the new content end text.
	fn set_content_end(&mut self, content_end: &java::lang::String) {
		self.contentEnd = ObjectUtils::to_string(content_end);
	}

	/// Sets the content start text.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param contentStart the new content start text.
	fn set_content_start(&mut self, content_start: &java::lang::String) {
		self.contentStart = ObjectUtils::to_string(content_start);
	}

	/// Sets whether to use full detail when the caller doesn't specify.
	/// @param defaultFullDetail the new defaultFullDetail flag.
	fn set_default_full_detail(&mut self, default_full_detail: bool) {
		self.defaultFullDetail = default_full_detail;
	}

	/// Sets the field name value separator text.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param fieldNameValueSeparator the new field name value separator text.
	fn set_field_name_value_separator(&mut self, field_name_value_separator: &java::lang::String) {
		self.fieldNameValueSeparator = ObjectUtils::to_string(field_name_value_separator);
	}

	/// Sets the field separator text.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param fieldSeparator the new field separator text.
	fn set_field_separator(&mut self, field_separator: &java::lang::String) {
		self.fieldSeparator = ObjectUtils::to_string(field_separator);
	}

	/// Sets whether the field separator should be added at the end of each buffer.
	/// @param fieldSeparatorAtEnd the fieldSeparatorAtEnd flag.
	/// @since 2.0
	fn set_field_separator_at_end(&mut self, field_separator_at_end: bool) {
		self.fieldSeparatorAtEnd = field_separator_at_end;
	}

	/// Sets whether the field separator should be added at the start of each buffer.
	/// @param fieldSeparatorAtStart the fieldSeparatorAtStart flag.
	/// @since 2.0
	fn set_field_separator_at_start(&mut self, field_separator_at_start: bool) {
		self.fieldSeparatorAtStart = field_separator_at_start;
	}

	/// Sets the text to output when {@code null} found.
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param nullText the new text to output when null found.
	fn set_null_text(&mut self, null_text: &java::lang::String) {
		self.nullText = ObjectUtils::to_string(null_text);
	}

	/// Sets the end text to output when a {@link Collection}, {@link Map} or array size is output.
	/// <p>
	/// This is output after the size value.
	/// </p>
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param sizeEndText the new end of size text.
	fn set_size_end_text(&mut self, size_end_text: &java::lang::String) {
		self.sizeEndText = ObjectUtils::to_string(size_end_text);
	}

	/// Sets the start text to output when a {@link Collection}, {@link Map} or array size is output.
	/// <p>
	/// This is output before the size value.
	/// </p>
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param sizeStartText the new start of size text.
	fn set_size_start_text(&mut self, size_start_text: &java::lang::String) {
		self.sizeStartText = ObjectUtils::to_string(size_start_text);
	}

	/// Sets the end text to output when an {@link Object} is output in summary mode.
	/// <p>
	/// This is output after the size value.
	/// </p>
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param summaryObjectEndText the new end of summary text.
	fn set_summary_object_end_text(&mut self, summary_object_end_text: &java::lang::String) {
		self.summaryObjectEndText = ObjectUtils::to_string(summary_object_end_text);
	}

	/// Sets the start text to output when an {@link Object} is output in summary mode.
	/// <p>
	/// This is output before the size value.
	/// </p>
	/// <p>
	/// {@code null} is accepted, but will be converted to an empty String.
	/// </p>
	/// @param summaryObjectStartText the new start of summary text.
	fn set_summary_object_start_text(&mut self, summary_object_start_text: &java::lang::String) {
		self.summaryObjectStartText = ObjectUtils::to_string(summary_object_start_text);
	}

	/// Sets whether to use the class name.
	/// @param useClassName the new useClassName flag.
	fn set_use_class_name(&mut self, use_class_name: bool) {
		self.useClassName = use_class_name;
	}

	/// Sets whether to use the field names passed in.
	/// @param useFieldNames the new useFieldNames flag.
	fn set_use_field_names(&mut self, use_field_names: bool) {
		self.useFieldNames = use_field_names;
	}

	/// Sets whether to use the identity hash code.
	/// @param useIdentityHashCode the new useIdentityHashCode flag.
	fn set_use_identity_hash_code(&mut self, use_identity_hash_code: bool) {
		self.useIdentityHashCode = use_identity_hash_code;
	}

	/// Sets whether to output short or long class names.
	/// @param useShortClassName the new useShortClassName flag.
	/// @since 2.0
	fn set_use_short_class_name(&mut self, use_short_class_name: bool) {
		self.useShortClassName = use_short_class_name;
	}
}

impl java::io::Serializable for ToStringStyle {}

pub static DEFAULT_STYLE: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle = DefaultToStringStyle::new();

pub static MULTI_LINE_STYLE: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle = MultiLineToStringStyle::new();

pub static NO_FIELD_NAMES_STYLE: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle = NoFieldNameToStringStyle::new();

pub static SHORT_PREFIX_STYLE: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle = ShortPrefixToStringStyle::new();

pub static SIMPLE_STYLE: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle = SimpleToStringStyle::new();

pub static NO_CLASS_NAME_STYLE: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle = NoClassNameToStringStyle::new();

pub static JSON_STYLE: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle = JsonToStringStyle::new();

static REGISTRY: java::lang::ThreadLocal = ThreadLocal::withInitial(WeakHashMap::new);

/// Default {@link ToStringStyle}.
/// <p>
/// This is an inner class rather than using {@link StandardToStringStyle} to ensure its immutability.
/// </p>
struct DefaultToStringStyle {
	base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle,
}

impl DefaultToStringStyle {
	const serialVersionUID: i64 = 1;

	fn new() -> crate::org::apache::commons::lang3::builder::to_string_style::DefaultToStringStyle {
		let mut self_ = DefaultToStringStyle {
			base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::new(),
		};
		self_
	}

	/// Ensure Singleton after serialization.
	/// @return the singleton.
	fn read_resolve(&self) -> java::lang::Object {
		return crate::org::apache::commons::lang3::builder::to_string_style::DEFAULT_STYLE;
	}
}

impl java::io::Serializable for DefaultToStringStyle {}

/// {@link ToStringStyle} that outputs with JSON format.
/// <p>
/// This is an inner class rather than using {@link StandardToStringStyle} to ensure its immutability.
/// </p>
/// @since 3.4
/// @see <a href="https://www.json.org/">json.org</a>
struct JsonToStringStyle {
	base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle,
}

impl JsonToStringStyle {
	const serialVersionUID: i64 = 1;

	const FIELD_NAME_QUOTE: java::lang::String = "\"";

	fn new() -> crate::org::apache::commons::lang3::builder::to_string_style::JsonToStringStyle {
		let mut self_ = JsonToStringStyle {
			base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::new(),
		};

		self_.set_use_class_name(false);
		self_.set_use_identity_hash_code(false);
		self_.set_content_start("{");
		self_.set_content_end("}");
		self_.set_array_start("[");
		self_.set_array_end("]");
		self_.set_field_separator(",");
		self_.set_field_name_value_separator(":");
		self_.set_null_text("null");
		self_.set_summary_object_start_text("\"<");
		self_.set_summary_object_end_text(">\"");
		self_.set_size_start_text("\"<size=");
		self_.set_size_end_text(">\"");
		self_
	}

	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[bool], full_detail: &java::lang::Boolean) {
		self.check_append_input(field_name, full_detail);
		self.base.append(buffer, field_name, array, full_detail);
	}

	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i8], full_detail: &java::lang::Boolean) {
		self.check_append_input(field_name, full_detail);
		self.base.append(buffer, field_name, array, full_detail);
	}

	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[u16], full_detail: &java::lang::Boolean) {
		self.check_append_input(field_name, full_detail);
		self.base.append(buffer, field_name, array, full_detail);
	}

	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[f64], full_detail: &java::lang::Boolean) {
		self.check_append_input(field_name, full_detail);
		self.base.append(buffer, field_name, array, full_detail);
	}

	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[f32], full_detail: &java::lang::Boolean) {
		self.check_append_input(field_name, full_detail);
		self.base.append(buffer, field_name, array, full_detail);
	}

	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i32], full_detail: &java::lang::Boolean) {
		self.check_append_input(field_name, full_detail);
		self.base.append(buffer, field_name, array, full_detail);
	}

	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i64], full_detail: &java::lang::Boolean) {
		self.check_append_input(field_name, full_detail);
		self.base.append(buffer, field_name, array, full_detail);
	}

	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: &java::lang::Object, full_detail: &java::lang::Boolean) {
		self.check_append_input(field_name, full_detail);
		self.base.append(buffer, field_name, value, full_detail);
	}

	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[java::lang::Object], full_detail: &java::lang::Boolean) {
		self.check_append_input(field_name, full_detail);
		self.base.append(buffer, field_name, array, full_detail);
	}

	pub fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[i16], full_detail: &java::lang::Boolean) {
		self.check_append_input(field_name, full_detail);
		self.base.append(buffer, field_name, array, full_detail);
	}

	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: u16) {
		self.append_value_as_string(buffer, &String::valueOf(value));
	}

	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, coll: &java::util::Collection) {
		if coll != null && !coll.isEmpty() {
			buffer.append(&self.get_array_start());
			let mut i: i32 = 0;
			for /* final */ item in coll {
				self.append_detail(buffer, field_name, { let i_ = i; i += 1; i_ }, item);
			}
			buffer.append(&self.get_array_end());
			return;
		}
		buffer.append(coll);
	}

	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, map: &java::util::Map) {
		if map != null && !map.isEmpty() {
			buffer.append(&self.get_content_start());
			let mut first_item: bool = true;
			for /* final */ entry in map.entrySet() {
				/* final */ let key_str: String = Objects::toString(&entry.getKey(), null);
				if key_str != null {
					if first_item {
						first_item = false;
					} else {
						self.append_field_end(buffer, key_str);
					}
					self.append_field_start(buffer, key_str);
					/* final */ let value: Object = entry.getValue();
					if value == null {
						self.append_null_text(buffer, key_str);
					} else {
						self.append_internal(buffer, key_str, value, true);
					}
				}
			}
			buffer.append(&self.get_content_end());
			return;
		}
		buffer.append(map);
	}

	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: &java::lang::Object) {
		if value == null {
			self.append_null_text(buffer, field_name);
			return;
		}
		if java::lang::instance_of::<String>(value) || java::lang::instance_of::<Character>(value) {
			self.append_value_as_string(buffer, &value.toString());
			return;
		}
		if java::lang::instance_of::<Number>(value) || java::lang::instance_of::<Boolean>(value) {
			buffer.append(value);
			return;
		}
		/* final */ let value_as_string: String = value.toString();
		if self.is_json_object(value_as_string) || self.is_json_array(value_as_string) {
			buffer.append(value);
			return;
		}
		self.append_detail(buffer, field_name, value_as_string);
	}

	fn append_field_start(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String) /* thrown(java.io.UncheckedIOException | java.lang.UnsupportedOperationException) */ {
		self.check_field_name(field_name)?;
		self.base.append_field_start(buffer, crate::org::apache::commons::lang3::builder::to_string_style::JsonToStringStyle::FIELD_NAME_QUOTE + StringEscapeUtils::escape_json(field_name)? + crate::org::apache::commons::lang3::builder::to_string_style::JsonToStringStyle::FIELD_NAME_QUOTE);
	}

	/// Appends the given String enclosed in double-quotes to the given StringBuffer.
	/// @param buffer the StringBuffer to append the value to.
	/// @param value  the value to append.
	fn append_value_as_string(&self, buffer: &java::lang::StringBuffer, value: &java::lang::String) /* thrown(java.io.UncheckedIOException) */ {
		buffer.append('"').append(&StringEscapeUtils::escape_json(value)?).append('"');
	}

	fn check_append_input(&self, field_name: &java::lang::String, full_detail: &java::lang::Boolean) /* thrown(java.lang.UnsupportedOperationException) */ {
		self.check_field_name(field_name)?;
		self.check_is_full_detail(full_detail)?;
	}

	fn check_field_name(&self, field_name: &java::lang::String) /* thrown(java.lang.UnsupportedOperationException) */ {
		if field_name == null {
			return Err(UnsupportedOperationException::new("Field names are mandatory when using JsonToStringStyle"));
		}
	}

	fn check_is_full_detail(&self, full_detail: &java::lang::Boolean) /* thrown(java.lang.UnsupportedOperationException) */ {
		if !self.is_full_detail(full_detail) {
			return Err(UnsupportedOperationException::new("FullDetail must be true when using JsonToStringStyle"));
		}
	}

	fn is_json_array(&self, value_as_string: &java::lang::String) -> bool {
		return value_as_string.startsWith(&self.get_array_start()) && value_as_string.endsWith(&self.get_array_end());
	}

	fn is_json_object(&self, value_as_string: &java::lang::String) -> bool {
		return value_as_string.startsWith(&self.get_content_start()) && value_as_string.endsWith(&self.get_content_end());
	}

	/// Ensure Singleton after serialization.
	/// @return the singleton
	fn read_resolve(&self) -> java::lang::Object {
		return crate::org::apache::commons::lang3::builder::to_string_style::JSON_STYLE;
	}
}

impl java::io::Serializable for JsonToStringStyle {}

/// {@link ToStringStyle} that outputs on multiple lines.
/// <p>
/// This is an inner class rather than using {@link StandardToStringStyle} to ensure its immutability.
/// </p>
struct MultiLineToStringStyle {
	base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle,
}

impl MultiLineToStringStyle {
	const serialVersionUID: i64 = 1;

	fn new() -> crate::org::apache::commons::lang3::builder::to_string_style::MultiLineToStringStyle {
		let mut self_ = MultiLineToStringStyle {
			base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::new(),
		};

		self_.set_content_start("[");
		self_.set_field_separator(System::lineSeparator() + "  ");
		self_.set_field_separator_at_start(true);
		self_.set_content_end(System::lineSeparator() + "]");
		self_
	}

	/// Ensure Singleton after serialization.
	/// @return the singleton.
	fn read_resolve(&self) -> java::lang::Object {
		return crate::org::apache::commons::lang3::builder::to_string_style::MULTI_LINE_STYLE;
	}
}

impl java::io::Serializable for MultiLineToStringStyle {}

/// {@link ToStringStyle} that does not print out the class name and identity hash code but prints content start and field names.
/// <p>
/// This is an inner class rather than using {@link StandardToStringStyle} to ensure its immutability.
/// </p>
struct NoClassNameToStringStyle {
	base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle,
}

impl NoClassNameToStringStyle {
	const serialVersionUID: i64 = 1;

	fn new() -> crate::org::apache::commons::lang3::builder::to_string_style::NoClassNameToStringStyle {
		let mut self_ = NoClassNameToStringStyle {
			base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::new(),
		};

		self_.set_use_class_name(false);
		self_.set_use_identity_hash_code(false);
		self_
	}

	/// Ensure Singleton after serialization.
	/// @return the singleton
	fn read_resolve(&self) -> java::lang::Object {
		return crate::org::apache::commons::lang3::builder::to_string_style::NO_CLASS_NAME_STYLE;
	}
}

impl java::io::Serializable for NoClassNameToStringStyle {}

/// {@link ToStringStyle} that does not print out the field names.
/// <p>
/// This is an inner class rather than using {@link StandardToStringStyle} to ensure its immutability.
/// </p>
struct NoFieldNameToStringStyle {
	base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle,
}

impl NoFieldNameToStringStyle {
	const serialVersionUID: i64 = 1;

	fn new() -> crate::org::apache::commons::lang3::builder::to_string_style::NoFieldNameToStringStyle {
		let mut self_ = NoFieldNameToStringStyle {
			base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::new(),
		};

		self_.set_use_field_names(false);
		self_
	}

	/// Ensure Singleton after serialization.
	/// @return the singleton
	fn read_resolve(&self) -> java::lang::Object {
		return crate::org::apache::commons::lang3::builder::to_string_style::NO_FIELD_NAMES_STYLE;
	}
}

impl java::io::Serializable for NoFieldNameToStringStyle {}

/// {@link ToStringStyle} that prints out the short class name and no identity hash code.
/// <p>
/// This is an inner class rather than using {@link StandardToStringStyle} to ensure its immutability.
/// </p>
struct ShortPrefixToStringStyle {
	base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle,
}

impl ShortPrefixToStringStyle {
	const serialVersionUID: i64 = 1;

	fn new() -> crate::org::apache::commons::lang3::builder::to_string_style::ShortPrefixToStringStyle {
		let mut self_ = ShortPrefixToStringStyle {
			base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::new(),
		};

		self_.set_use_short_class_name(true);
		self_.set_use_identity_hash_code(false);
		self_
	}

	/// Ensure {@code Singleton} after serialization.
	/// @return the singleton.
	fn read_resolve(&self) -> java::lang::Object {
		return crate::org::apache::commons::lang3::builder::to_string_style::SHORT_PREFIX_STYLE;
	}
}

impl java::io::Serializable for ShortPrefixToStringStyle {}

/// {@link ToStringStyle} that does not print out the class name, identity hash code, content start or field name.
/// <p>
/// This is an inner class rather than using {@link StandardToStringStyle} to ensure its immutability.
/// </p>
struct SimpleToStringStyle {
	base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle,
}

impl SimpleToStringStyle {
	const serialVersionUID: i64 = 1;

	fn new() -> crate::org::apache::commons::lang3::builder::to_string_style::SimpleToStringStyle {
		let mut self_ = SimpleToStringStyle {
			base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::new(),
		};

		self_.set_use_class_name(false);
		self_.set_use_identity_hash_code(false);
		self_.set_use_field_names(false);
		self_.set_content_start(crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
		self_.set_content_end(crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
		self_
	}

	/// Ensure <code>Singleton</ode> after serialization.
	/// @return the singleton
	fn read_resolve(&self) -> java::lang::Object {
		return crate::org::apache::commons::lang3::builder::to_string_style::SIMPLE_STYLE;
	}
}

impl java::io::Serializable for SimpleToStringStyle {}