use java::util::Objects;
use crate::org::apache::commons::lang3::object_utils::ObjectUtils;

/// Assists in implementing {@link Object#toString()} methods.
/// <p>This class enables a good and consistent {@code toString()} to be built for any
/// class or object. This class aims to simplify the process by:</p>
/// <ul>
/// <li>allowing field names</li>
/// <li>handling all types consistently</li>
/// <li>handling nulls consistently</li>
/// <li>outputting arrays and multi-dimensional arrays</li>
/// <li>enabling the detail level to be controlled for Objects and Collections</li>
/// <li>handling class hierarchies</li>
/// </ul>
/// <p>To use this class write code as follows:</p>
/// <pre>
/// public class Person {
/// String name;
/// int age;
/// boolean smoker;
/// ...
/// public String toString() {
/// return new ToStringBuilder(this).
/// append("name", name).
/// append("age", age).
/// append("smoker", smoker).
/// toString();
/// }
/// }
/// </pre>
/// <p>This will produce a toString of the format:
/// {@code Person@7f54[name=Stephen,age=29,smoker=false]}</p>
/// <p>To add the superclass {@code toString}, use {@link #appendSuper}.
/// To append the {@code toString} from an object that is delegated
/// to (or any other object), use {@link #appendToString}.</p>
/// <p>Alternatively, there is a method that uses reflection to determine
/// the fields to test. Because these fields are usually private, the method,
/// {@code reflectionToString}, uses {@code AccessibleObject.setAccessible} to
/// change the visibility of the fields. This will fail under a security manager,
/// unless the appropriate permissions are set up correctly. It is also
/// slower than testing explicitly.</p>
/// <p>A typical invocation for this method would look like:</p>
/// <pre>
/// public String toString() {
/// return ToStringBuilder.reflectionToString(this);
/// }
/// </pre>
/// <p>You can also use the builder to debug 3rd party objects:</p>
/// <pre>
/// System.out.println("An object: " + ToStringBuilder.reflectionToString(anObject));
/// </pre>
/// <p>The exact format of the {@code toString} is determined by
/// the {@link ToStringStyle} passed into the constructor.</p>
/// @since 1.0
pub struct ToStringBuilder {
	buffer: java::lang::StringBuffer,
	object: java::lang::Object,
	style: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle,
}

impl ToStringBuilder {
	/// Gets the default {@link ToStringStyle} to use.
	/// <p>This method gets a singleton default value, typically for the whole JVM.
	/// Changing this default should generally only be done during application startup.
	/// It is recommended to pass a {@link ToStringStyle} to the constructor instead
	/// of using this global default.</p>
	/// <p>This method can be used from multiple threads.
	/// Internally, a {@code volatile} variable is used to provide the guarantee
	/// that the latest value set using {@link #setDefaultStyle} is the value returned.
	/// It is strongly recommended that the default style is only changed during application startup.</p>
	/// <p>One reason for changing the default could be to have a verbose style during
	/// development and a compact style in production.</p>
	/// @return the default {@link ToStringStyle}, never null
	pub fn get_default_style() -> crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle {
		return crate::org::apache::commons::lang3::builder::to_string_builder::defaultStyle;
	}

	/// Uses {@link ReflectionToStringBuilder} to generate a
	/// {@code toString} for the specified object.
	/// @param object  the Object to be output
	/// @return the String result
	/// @see ReflectionToStringBuilder#toString(Object)
	pub fn reflection_to_string(object: &java::lang::Object) -> java::lang::String {
		return ReflectionToStringBuilder::to_string(object);
	}

	/// Uses {@link ReflectionToStringBuilder} to generate a
	/// {@code toString} for the specified object.
	/// @param object  the Object to be output
	/// @param style  the style of the {@code toString} to create, may be {@code null}
	/// @return the String result
	/// @see ReflectionToStringBuilder#toString(Object,ToStringStyle)
	pub fn reflection_to_string(object: &java::lang::Object, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle) -> java::lang::String {
		return ReflectionToStringBuilder::to_string(object, style);
	}

	/// Uses {@link ReflectionToStringBuilder} to generate a
	/// {@code toString} for the specified object.
	/// @param object  the Object to be output
	/// @param style  the style of the {@code toString} to create, may be {@code null}
	/// @param outputTransients  whether to include transient fields
	/// @return the String result
	/// @see ReflectionToStringBuilder#toString(Object,ToStringStyle,boolean)
	pub fn reflection_to_string(object: &java::lang::Object, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle, output_transients: bool) -> java::lang::String {
		return ReflectionToStringBuilder::to_string(object, style, output_transients, false, null);
	}

	/// Uses {@link ReflectionToStringBuilder} to generate a
	/// {@code toString} for the specified object.
	/// @param <T> the type of the object
	/// @param object  the Object to be output
	/// @param style  the style of the {@code toString} to create, may be {@code null}
	/// @param outputTransients  whether to include transient fields
	/// @param reflectUpToClass  the superclass to reflect up to (inclusive), may be {@code null}
	/// @return the String result
	/// @see ReflectionToStringBuilder#toString(Object,ToStringStyle,boolean,boolean,Class)
	/// @since 2.0
	pub fn reflection_to_string<T>(object: T, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle, output_transients: bool, reflect_up_to_class: &java::lang::Class) -> java::lang::String {
		return ReflectionToStringBuilder::to_string(object, style, output_transients, false, reflect_up_to_class);
	}

	/// Sets the default {@link ToStringStyle} to use.
	/// <p>This method sets a singleton default value, typically for the whole JVM.
	/// Changing this default should generally only be done during application startup.
	/// It is recommended to pass a {@link ToStringStyle} to the constructor instead
	/// of changing this global default.</p>
	/// <p>This method is not intended for use from multiple threads.
	/// Internally, a {@code volatile} variable is used to provide the guarantee
	/// that the latest value set is the value returned from {@link #getDefaultStyle}.</p>
	/// @param style  the default {@link ToStringStyle}
	/// @throws NullPointerException if the style is {@code null}
	pub fn set_default_style(style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle) {
		crate::org::apache::commons::lang3::builder::to_string_builder::defaultStyle = Objects::requireNonNull(style, "style");
	}

	pub fn new(object: &java::lang::Object) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		let mut self_ = ToStringBuilder::new(object, null, null);
		self_
	}

	pub fn new(object: &java::lang::Object, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		let mut self_ = ToStringBuilder::new(object, style, null);
		self_
	}

	pub fn new(object: &java::lang::Object, style: &mut crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle, buffer: &mut java::lang::StringBuffer) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		let mut self_ = ToStringBuilder {
			buffer: null,
			object: null,
			style: null,
		};

		if style == null {
			style = crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder::get_default_style();
		}
		if buffer == null {
			buffer = StringBuffer::new(512);
		}
		self_.buffer = buffer;
		self_.style = style;
		self_.object = object;
		style.append_start(buffer, object);
		self_
	}

	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, value);
		return self;
	}

	/// Append to the {@code toString} a {@code boolean}
	/// array.
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, array: &[bool]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, array, null);
		return self;
	}

	/// Append to the {@code toString} a {@code byte}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, value: i8) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, value);
		return self;
	}

	/// Append to the {@code toString} a {@code byte}
	/// array.
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, array: &[i8]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, array, null);
		return self;
	}

	/// Append to the {@code toString} a {@code char}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, value: u16) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, value);
		return self;
	}

	/// Append to the {@code toString} a {@code char}
	/// array.
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, array: &[u16]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, array, null);
		return self;
	}

	/// Append to the {@code toString} a {@code double}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, value: f64) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, value);
		return self;
	}

	/// Append to the {@code toString} a {@code double}
	/// array.
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, array: &[f64]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, array, null);
		return self;
	}

	/// Append to the {@code toString} a {@code float}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, value: f32) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, value);
		return self;
	}

	/// Append to the {@code toString} a {@code float}
	/// array.
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, array: &[f32]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, array, null);
		return self;
	}

	/// Append to the {@code toString} an {@code int}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, value: i32) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, value);
		return self;
	}

	/// Append to the {@code toString} an {@code int}
	/// array.
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, array: &[i32]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, array, null);
		return self;
	}

	/// Append to the {@code toString} a {@code long}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, value: i64) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, value);
		return self;
	}

	/// Append to the {@code toString} a {@code long}
	/// array.
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, array: &[i64]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, array, null);
		return self;
	}

	/// Append to the {@code toString} an {@link Object}
	/// value.
	/// @param obj  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, obj: &java::lang::Object) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, obj, null);
		return self;
	}

	/// Append to the {@code toString} an {@link Object}
	/// array.
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, array: &[java::lang::Object]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, array, null);
		return self;
	}

	/// Append to the {@code toString} a {@code short}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, value: i16) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, value);
		return self;
	}

	/// Append to the {@code toString} a {@code short}
	/// array.
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, array: &[i16]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, null, array, null);
		return self;
	}

	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param fieldName  the field name
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, value);
		return self;
	}

	/// Append to the {@code toString} a {@code boolean}
	/// array.
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[bool]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, null);
		return self;
	}

	/// Append to the {@code toString} a {@code boolean}
	/// array.
	/// <p>A boolean parameter controls the level of detail to show.
	/// Setting {@code true} will output the array in full. Setting
	/// {@code false} will output a summary, typically the size of
	/// the array.</p>
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @param fullDetail  {@code true} for detail, {@code false}
	/// for summary info
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[bool], full_detail: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, &Boolean::valueOf(full_detail));
		return self;
	}

	/// Append to the {@code toString} an {@code byte}
	/// value.
	/// @param fieldName  the field name
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, value: i8) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, value);
		return self;
	}

	/// Append to the {@code toString} a {@code byte} array.
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[i8]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, null);
		return self;
	}

	/// Append to the {@code toString} a {@code byte}
	/// array.
	/// <p>A boolean parameter controls the level of detail to show.
	/// Setting {@code true} will output the array in full. Setting
	/// {@code false} will output a summary, typically the size of
	/// the array.
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @param fullDetail  {@code true} for detail, {@code false}
	/// for summary info
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[i8], full_detail: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, &Boolean::valueOf(full_detail));
		return self;
	}

	/// Append to the {@code toString} a {@code char}
	/// value.
	/// @param fieldName  the field name
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, value: u16) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, value);
		return self;
	}

	/// Append to the {@code toString} a {@code char}
	/// array.
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[u16]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, null);
		return self;
	}

	/// Append to the {@code toString} a {@code char}
	/// array.
	/// <p>A boolean parameter controls the level of detail to show.
	/// Setting {@code true} will output the array in full. Setting
	/// {@code false} will output a summary, typically the size of
	/// the array.</p>
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @param fullDetail  {@code true} for detail, {@code false}
	/// for summary info
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[u16], full_detail: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, &Boolean::valueOf(full_detail));
		return self;
	}

	/// Append to the {@code toString} a {@code double}
	/// value.
	/// @param fieldName  the field name
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, value: f64) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, value);
		return self;
	}

	/// Append to the {@code toString} a {@code double}
	/// array.
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[f64]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, null);
		return self;
	}

	/// Append to the {@code toString} a {@code double}
	/// array.
	/// <p>A boolean parameter controls the level of detail to show.
	/// Setting {@code true} will output the array in full. Setting
	/// {@code false} will output a summary, typically the size of
	/// the array.</p>
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @param fullDetail  {@code true} for detail, {@code false}
	/// for summary info
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[f64], full_detail: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, &Boolean::valueOf(full_detail));
		return self;
	}

	/// Append to the {@code toString} an {@code float}
	/// value.
	/// @param fieldName  the field name
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, value: f32) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, value);
		return self;
	}

	/// Append to the {@code toString} a {@code float}
	/// array.
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[f32]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, null);
		return self;
	}

	/// Append to the {@code toString} a {@code float}
	/// array.
	/// <p>A boolean parameter controls the level of detail to show.
	/// Setting {@code true} will output the array in full. Setting
	/// {@code false} will output a summary, typically the size of
	/// the array.</p>
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @param fullDetail  {@code true} for detail, {@code false}
	/// for summary info
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[f32], full_detail: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, &Boolean::valueOf(full_detail));
		return self;
	}

	/// Append to the {@code toString} an {@code int}
	/// value.
	/// @param fieldName  the field name
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, value: i32) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, value);
		return self;
	}

	/// Append to the {@code toString} an {@code int}
	/// array.
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[i32]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, null);
		return self;
	}

	/// Append to the {@code toString} an {@code int}
	/// array.
	/// <p>A boolean parameter controls the level of detail to show.
	/// Setting {@code true} will output the array in full. Setting
	/// {@code false} will output a summary, typically the size of
	/// the array.</p>
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @param fullDetail  {@code true} for detail, {@code false}
	/// for summary info
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[i32], full_detail: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, &Boolean::valueOf(full_detail));
		return self;
	}

	/// Append to the {@code toString} a {@code long}
	/// value.
	/// @param fieldName  the field name
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, value: i64) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, value);
		return self;
	}

	/// Append to the {@code toString} a {@code long}
	/// array.
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[i64]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, null);
		return self;
	}

	/// Append to the {@code toString} a {@code long}
	/// array.
	/// <p>A boolean parameter controls the level of detail to show.
	/// Setting {@code true} will output the array in full. Setting
	/// {@code false} will output a summary, typically the size of
	/// the array.</p>
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @param fullDetail  {@code true} for detail, {@code false}
	/// for summary info
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[i64], full_detail: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, &Boolean::valueOf(full_detail));
		return self;
	}

	/// Append to the {@code toString} an {@link Object}
	/// value.
	/// @param fieldName  the field name
	/// @param obj  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, obj: &java::lang::Object) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, obj, null);
		return self;
	}

	/// Append to the {@code toString} an {@link Object}
	/// value.
	/// @param fieldName  the field name
	/// @param obj  the value to add to the {@code toString}
	/// @param fullDetail  {@code true} for detail,
	/// {@code false} for summary info
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, obj: &java::lang::Object, full_detail: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, obj, &Boolean::valueOf(full_detail));
		return self;
	}

	/// Append to the {@code toString} an {@link Object}
	/// array.
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[java::lang::Object]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, null);
		return self;
	}

	/// Append to the {@code toString} an {@link Object}
	/// array.
	/// <p>A boolean parameter controls the level of detail to show.
	/// Setting {@code true} will output the array in full. Setting
	/// {@code false} will output a summary, typically the size of
	/// the array.</p>
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @param fullDetail  {@code true} for detail, {@code false}
	/// for summary info
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[java::lang::Object], full_detail: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, &Boolean::valueOf(full_detail));
		return self;
	}

	/// Append to the {@code toString} an {@code short}
	/// value.
	/// @param fieldName  the field name
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, value: i16) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, value);
		return self;
	}

	/// Append to the {@code toString} a {@code short}
	/// array.
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[i16]) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, null);
		return self;
	}

	/// Append to the {@code toString} a {@code short}
	/// array.
	/// <p>A boolean parameter controls the level of detail to show.
	/// Setting {@code true} will output the array in full. Setting
	/// {@code false} will output a summary, typically the size of
	/// the array.
	/// @param fieldName  the field name
	/// @param array  the array to add to the {@code toString}
	/// @param fullDetail  {@code true} for detail, {@code false}
	/// for summary info
	/// @return {@code this} instance.
	pub fn append(&self, field_name: &java::lang::String, array: &[i16], full_detail: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.style.append(self.buffer, field_name, array, &Boolean::valueOf(full_detail));
		return self;
	}

	/// Appends with the same format as the default {@code Object toString()
	/// } method. Appends the class name followed by
	/// {@link System#identityHashCode(Object)}.
	/// @param srcObject  the {@link Object} whose class name and id to output
	/// @return {@code this} instance.
	/// @throws NullPointerException if {@code srcObject} is {@code null}
	/// @since 2.0
	pub fn append_as_object_to_string(&self, src_object: &java::lang::Object) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		ObjectUtils::identity_to_string(&self.get_string_buffer(), src_object);
		return self;
	}

	/// Append the {@code toString} from the superclass.
	/// <p>This method assumes that the superclass uses the same {@link ToStringStyle}
	/// as this one.</p>
	/// <p>If {@code superToString} is {@code null}, no change is made.</p>
	/// @param superToString  the result of {@code super.toString()}
	/// @return {@code this} instance.
	/// @since 2.0
	pub fn append_super(&self, super_to_string: &java::lang::String) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		if super_to_string != null {
			self.style.append_super(self.buffer, super_to_string);
		}
		return self;
	}

	/// Append the {@code toString} from another object.
	/// <p>This method is useful where a class delegates most of the implementation of
	/// its properties to another class. You can then call {@code toString()} on
	/// the other class and pass the result into this method.</p>
	/// <pre>
	/// private AnotherObject delegate;
	/// private String fieldInThisClass;
	/// public String toString() {
	/// return new ToStringBuilder(this).
	/// appendToString(delegate.toString()).
	/// append(fieldInThisClass).
	/// toString();
	/// }</pre>
	/// <p>This method assumes that the other object uses the same {@link ToStringStyle}
	/// as this one.</p>
	/// <p>If the {@code toString} is {@code null}, no change is made.</p>
	/// @param toString  the result of {@code toString()} on another object
	/// @return {@code this} instance.
	/// @since 2.0
	pub fn append_to_string(&self, to_string: &java::lang::String) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		if to_string != null {
			self.style.append_to_string(self.buffer, to_string);
		}
		return self;
	}

	/// Returns the String that was build as an object representation. The
	/// default implementation utilizes the {@link #toString()} implementation.
	/// @return the String {@code toString}
	/// @see #toString()
	/// @since 3.0
	pub fn build(&self) -> java::lang::String {
		return self.to_string();
	}

	/// Gets the {@link Object} being output.
	/// @return The object being output.
	/// @since 2.0
	pub fn get_object(&self) -> java::lang::Object {
		return self.object;
	}

	/// Gets the {@link StringBuffer} being populated.
	/// @return the {@link StringBuffer} being populated
	pub fn get_string_buffer(&self) -> java::lang::StringBuffer {
		return self.buffer;
	}

	/// Gets the {@link ToStringStyle} being used.
	/// @return the {@link ToStringStyle} being used
	/// @since 2.0
	pub fn get_style(&self) -> crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle {
		return self.style;
	}

	/// Returns the built {@code toString}.
	/// <p>This method appends the end of data indicator, and can only be called once.
	/// Use {@link #getStringBuffer} to get the current string state.</p>
	/// <p>If the object is {@code null}, return the style's {@code nullText}</p>
	/// @return the String {@code toString}
	pub fn to_string(&self) -> java::lang::String {
		if self.get_object() == null {
			self.get_string_buffer().append(&self.get_style().get_null_text());
		} else {
			self.style.append_end(&self.get_string_buffer(), &self.get_object());
		}
		return self.get_string_buffer().toString();
	}
}

impl crate::org::apache::commons::lang3::builder::builder::Builder for ToStringBuilder {}

static defaultStyle: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle = crate::org::apache::commons::lang3::builder::to_string_style::DEFAULT_STYLE;