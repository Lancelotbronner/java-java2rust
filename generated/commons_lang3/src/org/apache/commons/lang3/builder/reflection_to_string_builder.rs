use java::lang::reflect::AccessibleObject;
use java::lang::reflect::Field;
use java::lang::reflect::Modifier;
use java::util::Arrays;
use java::util::Collection;
use java::util::Comparator;
use java::util::Objects;
use crate::org::apache::commons::lang3::array_sorter::ArraySorter;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::class_utils::ClassUtils;
use crate::org::apache::commons::lang3::stream::streams::Streams;

/// Assists in implementing {@link Object#toString()} methods using reflection.
/// <p>
/// This class uses reflection to determine the fields to append. Because these fields are usually private, the class
/// uses {@link java.lang.reflect.AccessibleObject#setAccessible(java.lang.reflect.AccessibleObject[], boolean)} to
/// change the visibility of the fields. This will fail under a security manager, unless the appropriate permissions are
/// set up correctly.
/// </p>
/// <p>
/// Using reflection to access (private) fields circumvents any synchronization protection guarding access to these
/// fields. If a toString method cannot safely read a field, you should exclude it from the toString method, or use
/// synchronization consistent with the class' lock management around the invocation of the method. Take special care to
/// exclude non-thread-safe collection classes, because these classes may throw ConcurrentModificationException if
/// modified while the toString method is executing.
/// </p>
/// <p>
/// A typical invocation for this method would look like:
/// </p>
/// <pre>
/// public String toString() {
/// return ReflectionToStringBuilder.toString(this);
/// }
/// </pre>
/// <p>
/// You can also use the builder to debug 3rd party objects:
/// </p>
/// <pre>
/// System.out.println(&quot;An object: &quot; + ReflectionToStringBuilder.toString(anObject));
/// </pre>
/// <p>
/// A subclass can control field output by overriding the methods:
/// </p>
/// <ul>
/// <li>{@link #accept(java.lang.reflect.Field)}</li>
/// <li>{@link #getValue(java.lang.reflect.Field)}</li>
/// </ul>
/// <p>
/// For example, this method does <em>not</em> include the {@code password} field in the returned {@link String}:
/// </p>
/// <pre>
/// public String toString() {
/// return (new ReflectionToStringBuilder(this) {
/// protected boolean accept(Field f) {
/// return super.accept(f) &amp;&amp; !f.getName().equals(&quot;password&quot;);
/// }
/// }).toString();
/// }
/// </pre>
/// <p>
/// Alternatively the {@link ToStringExclude} annotation can be used to exclude fields from being incorporated in the
/// result.
/// </p>
/// <p>
/// It is also possible to use the {@link ToStringSummary} annotation to output the summary information instead of the
/// detailed information of a field.
/// </p>
/// <p>
/// The exact format of the {@code toString} is determined by the {@link ToStringStyle} passed into the constructor.
/// </p>
/// <p>
/// <strong>Note:</strong> the default {@link ToStringStyle} will only do a "shallow" formatting, i.e. composed objects are not
/// further traversed. To get "deep" formatting, use an instance of {@link RecursiveToStringStyle}.
/// </p>
/// @since 2.0
pub trait ReflectionToStringBuilder: crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
	/// Returns whether or not to append the given {@link Field}.
	/// <ul>
	/// <li>Transient fields are appended only if {@link #isAppendTransients()} returns {@code true}.
	/// <li>Static fields are appended only if {@link #isAppendStatics()} returns {@code true}.
	/// <li>Inner class fields are not appended.</li>
	/// </ul>
	/// @param field
	/// The Field to test.
	/// @return Whether or not to append the given {@link Field}.
	fn accept(&self, field: &java::lang::reflect::Field) -> bool;
	/// Appends the fields and values defined by the given object of the given Class.
	/// <p>
	/// If a cycle is detected as an object is &quot;toString()'ed&quot;, such an object is rendered as if
	/// {@code Object.toString()} had been called and not implemented by the object.
	/// </p>
	/// @param clazz
	/// The class of object parameter
	fn append_fields_in(&self, clazz: &java::lang::Class) /* thrown(java.lang.IllegalStateException) */;
	/// Gets the excludeFieldNames.
	/// @return the excludeFieldNames.
	fn get_exclude_field_names(&self) -> &[java::lang::String];
	/// Gets the includeFieldNames
	/// @return the includeFieldNames.
	/// @since 3.13.0
	fn get_include_field_names(&self) -> &[java::lang::String];
	/// Gets the last super class to stop appending fields for.
	/// @return The last super class to stop appending fields for.
	fn get_up_to_class(&self) -> java::lang::Class;
	/// Calls {@code java.lang.reflect.Field.get(Object)}.
	/// @param field
	/// The Field to query.
	/// @return The Object from the given Field.
	/// @throws IllegalArgumentException
	/// see {@link java.lang.reflect.Field#get(Object)}
	/// @throws IllegalAccessException
	/// see {@link java.lang.reflect.Field#get(Object)}
	/// @see java.lang.reflect.Field#get(Object)
	fn get_value(&self, field: &java::lang::reflect::Field) -> java::lang::Object;
	/// Gets whether or not to append static fields.
	/// @return Whether or not to append static fields.
	/// @since 2.1
	fn is_append_statics(&self) -> bool;
	/// Gets whether or not to append transient fields.
	/// @return Whether or not to append transient fields.
	fn is_append_transients(&self) -> bool;
	/// Gets whether or not to append fields whose values are null.
	/// @return Whether or not to append fields whose values are null.
	/// @since 3.6
	fn is_exclude_null_values(&self) -> bool;
	/// Appends to the {@code toString} an {@link Object} array.
	/// @param array
	/// the array to add to the {@code toString}
	/// @return {@code this} instance.
	fn reflection_append_array(&self, array: &java::lang::Object) -> crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder;
	/// Sets whether or not to append static fields.
	/// @param appendStatics
	/// Whether or not to append static fields.
	/// @since 2.1
	fn set_append_statics(&mut self, append_statics: bool);
	/// Sets whether or not to append transient fields.
	/// @param appendTransients
	/// Whether or not to append transient fields.
	fn set_append_transients(&mut self, append_transients: bool);
	/// Sets the field names to exclude.
	/// @param excludeFieldNamesParam
	/// The excludeFieldNames to excluding from toString or {@code null}.
	/// @return {@code this}
	fn set_exclude_field_names(&mut self, exclude_field_names_param: &[java::lang::String]) -> crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder;
	/// Sets whether or not to append fields whose values are null.
	/// @param excludeNullValues
	/// Whether or not to append fields whose values are null.
	/// @since 3.6
	fn set_exclude_null_values(&mut self, exclude_null_values: bool);
	/// Sets the field names to include. {@code null} or empty means all fields are included. All fields are included by default. This method will override the default behavior.
	/// @param includeFieldNamesParam
	/// The includeFieldNames that must be on toString or {@code null}.
	/// @return {@code this}
	/// @since 3.13.0
	fn set_include_field_names(&mut self, include_field_names_param: &[java::lang::String]) -> crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder;
	/// Sets the last super class to stop appending fields for.
	/// @param clazz
	/// The last super class to stop appending fields for.
	fn set_up_to_class(&mut self, clazz: &java::lang::Class) /* thrown(java.lang.IllegalArgumentException) */;
	/// Validates that include and exclude names do not intersect.
	fn validate(&self) /* thrown(java.lang.IllegalStateException) */;
}

pub struct ReflectionToStringBuilder {
	base: crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder,
	append_statics: bool,
	append_transients: bool,
	exclude_null_values: bool,
	exclude_field_names: &[java::lang::String],
	include_field_names: &[java::lang::String],
	up_to_class: java::lang::Class,
}

impl crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder for ReflectionToStringBuilder {
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Append to the {@code toString} a {@code boolean}
	/// value.
	/// @param value  the value to add to the {@code toString}
	/// @return {@code this} instance.
	fn append(&self, value: bool) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		self.base.style.append(self.base.buffer, null, value);
		return self;
	}
	/// Appends with the same format as the default {@code Object toString()
	/// } method. Appends the class name followed by
	/// {@link System#identityHashCode(Object)}.
	/// @param srcObject  the {@link Object} whose class name and id to output
	/// @return {@code this} instance.
	/// @throws NullPointerException if {@code srcObject} is {@code null}
	/// @since 2.0
	fn append_as_object_to_string(&self, src_object: &java::lang::Object) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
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
	fn append_super(&self, super_to_string: &java::lang::String) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		if super_to_string != null {
			self.base.style.append_super(self.base.buffer, super_to_string);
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
	fn append_to_string(&self, to_string: &java::lang::String) -> crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder {
		if to_string != null {
			self.base.style.append_to_string(self.base.buffer, to_string);
		}
		return self;
	}
	/// Returns the String that was build as an object representation. The
	/// default implementation utilizes the {@link #toString()} implementation.
	/// @return the String {@code toString}
	/// @see #toString()
	/// @since 3.0
	fn build(&self) -> java::lang::String { self.to_string() }
	/// Gets the {@link Object} being output.
	/// @return The object being output.
	/// @since 2.0
	fn get_object(&self) -> java::lang::Object { self.base.object }
	/// Gets the {@link StringBuffer} being populated.
	/// @return the {@link StringBuffer} being populated
	fn get_string_buffer(&self) -> java::lang::StringBuffer { self.base.buffer }
	/// Gets the {@link ToStringStyle} being used.
	/// @return the {@link ToStringStyle} being used
	/// @since 2.0
	fn get_style(&self) -> crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle { self.base.style }
	/// Gets the String built by this builder.
	/// @return the built string
	fn to_string(&self) -> java::lang::String {
		if self.get_object() == null {
			return self.get_style().get_null_text();
		}
		self.validate()?;
		let mut clazz: Class = self.get_object().getClass();
		self.append_fields_in(clazz)?;
		while clazz.getSuperclass() != null && clazz != self.get_up_to_class() {
			clazz = clazz.getSuperclass();
			self.append_fields_in(clazz)?;
		}
		return self.base.to_string();
	}
}

impl crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder for ReflectionToStringBuilder {
	/// Returns whether or not to append the given {@link Field}.
	/// <ul>
	/// <li>Transient fields are appended only if {@link #isAppendTransients()} returns {@code true}.
	/// <li>Static fields are appended only if {@link #isAppendStatics()} returns {@code true}.
	/// <li>Inner class fields are not appended.</li>
	/// </ul>
	/// @param field
	/// The Field to test.
	/// @return Whether or not to append the given {@link Field}.
	fn accept(&self, field: &java::lang::reflect::Field) -> bool {
		if field.getName().indexOf(crate::org::apache::commons::lang3::class_utils::ClassUtils::INNER_CLASS_SEPARATOR_CHAR) != -1 {
			// Reject field from inner class.
			return false;
		}
		if Modifier::isTransient(&field.getModifiers()) && !self.is_append_transients() {
			// Reject transient fields.
			return false;
		}
		if Modifier::isStatic(&field.getModifiers()) && !self.is_append_statics() {
			// Reject static fields.
			return false;
		}
		if self.excludeFieldNames != null && Arrays::binarySearch(self.excludeFieldNames, &field.getName()) >= 0 {
			// Reject fields from the getExcludeFieldNames list.
			return false;
		}
		if ArrayUtils::is_not_empty(self.include_field_names) {
			// Accept fields from the getIncludeFieldNames list. {@code null} or empty means all fields are included. All fields are included by default.
			return Arrays::binarySearch(self.includeFieldNames, &field.getName()) >= 0;
		}
		return !field.isAnnotationPresent(java::lang::class_of::<ToStringExclude>());
	}
	/// Appends the fields and values defined by the given object of the given Class.
	/// <p>
	/// If a cycle is detected as an object is &quot;toString()'ed&quot;, such an object is rendered as if
	/// {@code Object.toString()} had been called and not implemented by the object.
	/// </p>
	/// @param clazz
	/// The class of object parameter
	fn append_fields_in(&self, clazz: &java::lang::Class) /* thrown(java.lang.IllegalStateException) */ {
		if clazz.isArray() {
			self.reflection_append_array(&self.get_object());
			return;
		}
		// The elements in the returned array are not sorted and are not in any particular order.
		/* final */ let fields: [Field; _] = ArraySorter::sort(&clazz.getDeclaredFields(), &Comparator::comparing(Field::getName));
		AccessibleObject::setAccessible(fields, true);
		for /* final */ field in fields {
			/* final */ let field_name: String = field.getName();
			if self.accept(field) {
				let r0 = 'try0: {
					// Warning: Field.get(Object) creates wrappers objects
					// for primitive types.
					/* final */ let field_value: Object = self.get_value(field);
					if !self.exclude_null_values || field_value != null {
						self.append(field_name, field_value, !field.isAnnotationPresent(java::lang::class_of::<ToStringSummary>()));
					}
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<IllegalAccessException>(e) => {
						// impossible happens.
						break 'try0 Err(IllegalStateException::new(e));
					},
					Err(_) => (),
					Ok(_) => (),
				}
			}
		}
	}
	/// Gets the excludeFieldNames.
	/// @return the excludeFieldNames.
	fn get_exclude_field_names(&self) -> &[java::lang::String] { self.excludeFieldNames.clone() }
	/// Gets the includeFieldNames
	/// @return the includeFieldNames.
	/// @since 3.13.0
	fn get_include_field_names(&self) -> &[java::lang::String] { self.includeFieldNames.clone() }
	/// Gets the last super class to stop appending fields for.
	/// @return The last super class to stop appending fields for.
	fn get_up_to_class(&self) -> java::lang::Class { self.upToClass }
	/// Calls {@code java.lang.reflect.Field.get(Object)}.
	/// @param field
	/// The Field to query.
	/// @return The Object from the given Field.
	/// @throws IllegalArgumentException
	/// see {@link java.lang.reflect.Field#get(Object)}
	/// @throws IllegalAccessException
	/// see {@link java.lang.reflect.Field#get(Object)}
	/// @see java.lang.reflect.Field#get(Object)
	fn get_value(&self, field: &java::lang::reflect::Field) -> java::lang::Object { field.get(&self.get_object()) }
	/// Gets whether or not to append static fields.
	/// @return Whether or not to append static fields.
	/// @since 2.1
	fn is_append_statics(&self) -> bool { self.appendStatics }
	/// Gets whether or not to append transient fields.
	/// @return Whether or not to append transient fields.
	fn is_append_transients(&self) -> bool { self.appendTransients }
	/// Gets whether or not to append fields whose values are null.
	/// @return Whether or not to append fields whose values are null.
	/// @since 3.6
	fn is_exclude_null_values(&self) -> bool { self.excludeNullValues }
	/// Appends to the {@code toString} an {@link Object} array.
	/// @param array
	/// the array to add to the {@code toString}
	/// @return {@code this} instance.
	fn reflection_append_array(&self, array: &java::lang::Object) -> crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder {
		self.get_style().reflection_append_array_detail(&self.get_string_buffer(), null, array);
		return self;
	}
	/// Sets whether or not to append static fields.
	/// @param appendStatics
	/// Whether or not to append static fields.
	/// @since 2.1
	fn set_append_statics(&mut self, append_statics: bool) { self.appendStatics = append_statics }
	/// Sets whether or not to append transient fields.
	/// @param appendTransients
	/// Whether or not to append transient fields.
	fn set_append_transients(&mut self, append_transients: bool) { self.appendTransients = append_transients }
	/// Sets the field names to exclude.
	/// @param excludeFieldNamesParam
	/// The excludeFieldNames to excluding from toString or {@code null}.
	/// @return {@code this}
	fn set_exclude_field_names(&mut self, exclude_field_names_param: &[java::lang::String]) -> crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder {
		if exclude_field_names_param == null {
			self.excludeFieldNames = null;
		} else {
			// clone and remove nulls
			self.excludeFieldNames = ArraySorter::sort(&crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder::to_no_null_string_array(exclude_field_names_param));
		}
		return self;
	}
	/// Sets whether or not to append fields whose values are null.
	/// @param excludeNullValues
	/// Whether or not to append fields whose values are null.
	/// @since 3.6
	fn set_exclude_null_values(&mut self, exclude_null_values: bool) { self.excludeNullValues = exclude_null_values }
	/// Sets the field names to include. {@code null} or empty means all fields are included. All fields are included by default. This method will override the default behavior.
	/// @param includeFieldNamesParam
	/// The includeFieldNames that must be on toString or {@code null}.
	/// @return {@code this}
	/// @since 3.13.0
	fn set_include_field_names(&mut self, include_field_names_param: &[java::lang::String]) -> crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder {
		if include_field_names_param == null {
			self.includeFieldNames = null;
		} else {
			// clone and remove nulls
			self.includeFieldNames = ArraySorter::sort(&crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder::to_no_null_string_array(include_field_names_param));
		}
		return self;
	}
	/// Sets the last super class to stop appending fields for.
	/// @param clazz
	/// The last super class to stop appending fields for.
	fn set_up_to_class(&mut self, clazz: &java::lang::Class) /* thrown(java.lang.IllegalArgumentException) */ {
		if clazz != null {
			/* final */ let object: Object = self.get_object();
			if object != null && !clazz.isInstance(object) {
				return Err(IllegalArgumentException::new("Specified class is not a superclass of the object"));
			}
		}
		self.upToClass = clazz;
	}
	/// Validates that include and exclude names do not intersect.
	fn validate(&self) /* thrown(java.lang.IllegalStateException) */ {
		if ArrayUtils::contains_any(self.excludeFieldNames, self.includeFieldNames as [Object; _]) {
			ToStringStyle::unregister(&self.get_object());
			return Err(IllegalStateException::new("includeFieldNames and excludeFieldNames must not intersect"));
		}
	}
}

impl ReflectionToStringBuilder {
	/// Converts the given Collection into an array of Strings. The returned array does not contain {@code null}
	/// entries. Note that {@link Arrays#sort(Object[])} will throw an {@link NullPointerException} if an array element
	/// is {@code null}.
	/// @param collection
	/// The collection to convert
	/// @return A new array of Strings.
	fn to_no_null_string_array(collection: &java::util::Collection) -> &[java::lang::String] {
		if collection == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::EMPTY_STRING_ARRAY;
		}
		return crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder::to_no_null_string_array(&collection.toArray());
	}

	/// Returns a new array of Strings without null elements. Internal method used to normalize exclude lists
	/// (arrays and collections). Note that {@link Arrays#sort(Object[])} will throw an {@link NullPointerException}
	/// if an array element is {@code null}.
	/// @param array
	/// The array to check
	/// @return The given array or a new array without null.
	fn to_no_null_string_array(array: &[java::lang::Object]) -> &[java::lang::String] {
		return Streams::non_null(array).map(Objects::toString).toArray([String; _]::new);
	}

	/// Builds a {@code toString} value using the default {@link ToStringStyle} through reflection.
	/// <p>
	/// It uses {@code AccessibleObject.setAccessible} to gain access to private fields. This means that it will
	/// throw a security exception if run under a security manager, if the permissions are not set up correctly. It is
	/// also not as efficient as testing explicitly.
	/// </p>
	/// <p>
	/// Transient members will be not be included, as they are likely derived. Static fields will not be included.
	/// Superclass fields will be appended.
	/// </p>
	/// @param object
	/// the Object to be output
	/// @return the String result
	/// @throws IllegalArgumentException
	/// if the Object is {@code null}
	/// @see ToStringExclude
	/// @see ToStringSummary
	pub fn to_string(object: &java::lang::Object) -> java::lang::String {
		return crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder::to_string(object, null, false, false, null);
	}

	/// Builds a {@code toString} value through reflection.
	/// <p>
	/// It uses {@code AccessibleObject.setAccessible} to gain access to private fields. This means that it will
	/// throw a security exception if run under a security manager, if the permissions are not set up correctly. It is
	/// also not as efficient as testing explicitly.
	/// </p>
	/// <p>
	/// Transient members will be not be included, as they are likely derived. Static fields will not be included.
	/// Superclass fields will be appended.
	/// </p>
	/// <p>
	/// If the style is {@code null}, the default {@link ToStringStyle} is used.
	/// </p>
	/// @param object
	/// the Object to be output
	/// @param style
	/// the style of the {@code toString} to create, may be {@code null}
	/// @return the String result
	/// @throws IllegalArgumentException
	/// if the Object or {@link ToStringStyle} is {@code null}
	/// @see ToStringExclude
	/// @see ToStringSummary
	pub fn to_string(object: &java::lang::Object, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle) -> java::lang::String {
		return crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder::to_string(object, style, false, false, null);
	}

	/// Builds a {@code toString} value through reflection.
	/// <p>
	/// It uses {@code AccessibleObject.setAccessible} to gain access to private fields. This means that it will
	/// throw a security exception if run under a security manager, if the permissions are not set up correctly. It is
	/// also not as efficient as testing explicitly.
	/// </p>
	/// <p>
	/// If the {@code outputTransients} is {@code true}, transient members will be output, otherwise they
	/// are ignored, as they are likely derived fields, and not part of the value of the Object.
	/// </p>
	/// <p>
	/// Static fields will not be included. Superclass fields will be appended.
	/// </p>
	/// <p>
	/// If the style is {@code null}, the default {@link ToStringStyle} is used.
	/// </p>
	/// @param object
	/// the Object to be output
	/// @param style
	/// the style of the {@code toString} to create, may be {@code null}
	/// @param outputTransients
	/// whether to include transient fields
	/// @return the String result
	/// @throws IllegalArgumentException
	/// if the Object is {@code null}
	/// @see ToStringExclude
	/// @see ToStringSummary
	pub fn to_string(object: &java::lang::Object, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle, output_transients: bool) -> java::lang::String {
		return crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder::to_string(object, style, output_transients, false, null);
	}

	/// Builds a {@code toString} value through reflection.
	/// <p>
	/// It uses {@code AccessibleObject.setAccessible} to gain access to private fields. This means that it will
	/// throw a security exception if run under a security manager, if the permissions are not set up correctly. It is
	/// also not as efficient as testing explicitly.
	/// </p>
	/// <p>
	/// If the {@code outputTransients} is {@code true}, transient fields will be output, otherwise they
	/// are ignored, as they are likely derived fields, and not part of the value of the Object.
	/// </p>
	/// <p>
	/// If the {@code outputStatics} is {@code true}, static fields will be output, otherwise they are
	/// ignored.
	/// </p>
	/// <p>
	/// Static fields will not be included. Superclass fields will be appended.
	/// </p>
	/// <p>
	/// If the style is {@code null}, the default {@link ToStringStyle} is used.
	/// </p>
	/// @param object
	/// the Object to be output
	/// @param style
	/// the style of the {@code toString} to create, may be {@code null}
	/// @param outputTransients
	/// whether to include transient fields
	/// @param outputStatics
	/// whether to include static fields
	/// @return the String result
	/// @throws IllegalArgumentException
	/// if the Object is {@code null}
	/// @see ToStringExclude
	/// @see ToStringSummary
	/// @since 2.1
	pub fn to_string(object: &java::lang::Object, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle, output_transients: bool, output_statics: bool) -> java::lang::String {
		return crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder::to_string(object, style, output_transients, output_statics, null);
	}

	/// Builds a {@code toString} value through reflection.
	/// <p>
	/// It uses {@code AccessibleObject.setAccessible} to gain access to private fields. This means that it will
	/// throw a security exception if run under a security manager, if the permissions are not set up correctly. It is
	/// also not as efficient as testing explicitly.
	/// </p>
	/// <p>
	/// If the {@code outputTransients} is {@code true}, transient fields will be output, otherwise they
	/// are ignored, as they are likely derived fields, and not part of the value of the Object.
	/// </p>
	/// <p>
	/// If the {@code outputStatics} is {@code true}, static fields will be output, otherwise they are
	/// ignored.
	/// </p>
	/// <p>
	/// Superclass fields will be appended up to and including the specified superclass. A null superclass is treated as
	/// {@link Object}.
	/// </p>
	/// <p>
	/// If the style is {@code null}, the default {@link ToStringStyle} is used.
	/// </p>
	/// @param <T>
	/// the type of the object
	/// @param object
	/// the Object to be output
	/// @param style
	/// the style of the {@code toString} to create, may be {@code null}
	/// @param outputTransients
	/// whether to include transient fields
	/// @param outputStatics
	/// whether to include static fields
	/// @param excludeNullValues
	/// whether to exclude fields whose values are null
	/// @param reflectUpToClass
	/// the superclass to reflect up to (inclusive), may be {@code null}
	/// @return the String result
	/// @throws IllegalArgumentException
	/// if the Object is {@code null}
	/// @see ToStringExclude
	/// @see ToStringSummary
	/// @since 3.6
	pub fn to_string<T>(object: T, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle, output_transients: bool, output_statics: bool, exclude_null_values: bool, reflect_up_to_class: &java::lang::Class) -> java::lang::String {
		return ReflectionToStringBuilder::new(object, style, null, reflect_up_to_class, output_transients, output_statics, exclude_null_values).to_string();
	}

	/// Builds a {@code toString} value through reflection.
	/// <p>
	/// It uses {@code AccessibleObject.setAccessible} to gain access to private fields. This means that it will
	/// throw a security exception if run under a security manager, if the permissions are not set up correctly. It is
	/// also not as efficient as testing explicitly.
	/// </p>
	/// <p>
	/// If the {@code outputTransients} is {@code true}, transient fields will be output, otherwise they
	/// are ignored, as they are likely derived fields, and not part of the value of the Object.
	/// </p>
	/// <p>
	/// If the {@code outputStatics} is {@code true}, static fields will be output, otherwise they are
	/// ignored.
	/// </p>
	/// <p>
	/// Superclass fields will be appended up to and including the specified superclass. A null superclass is treated as
	/// {@link Object}.
	/// </p>
	/// <p>
	/// If the style is {@code null}, the default {@link ToStringStyle} is used.
	/// </p>
	/// @param <T>
	/// the type of the object
	/// @param object
	/// the Object to be output
	/// @param style
	/// the style of the {@code toString} to create, may be {@code null}
	/// @param outputTransients
	/// whether to include transient fields
	/// @param outputStatics
	/// whether to include static fields
	/// @param reflectUpToClass
	/// the superclass to reflect up to (inclusive), may be {@code null}
	/// @return the String result
	/// @throws IllegalArgumentException
	/// if the Object is {@code null}
	/// @see ToStringExclude
	/// @see ToStringSummary
	/// @since 2.1
	pub fn to_string<T>(object: T, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle, output_transients: bool, output_statics: bool, reflect_up_to_class: &java::lang::Class) -> java::lang::String {
		return ReflectionToStringBuilder::new(object, style, null, reflect_up_to_class, output_transients, output_statics).to_string();
	}

	/// Builds a String for a toString method excluding the given field names.
	/// @param object
	/// The object to "toString".
	/// @param excludeFieldNames
	/// The field names to exclude. Null excludes nothing.
	/// @return The toString value.
	pub fn to_string_exclude(object: &java::lang::Object, exclude_field_names: &java::util::Collection) -> java::lang::String {
		return crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder::to_string_exclude(object, &crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder::to_no_null_string_array(exclude_field_names));
	}

	/// Builds a String for a toString method excluding the given field names.
	/// @param object
	/// The object to "toString".
	/// @param excludeFieldNames
	/// The field names to exclude
	/// @return The toString value.
	pub fn to_string_exclude(object: &java::lang::Object, exclude_field_names: &[java::lang::String]) -> java::lang::String {
		return ReflectionToStringBuilder::new(object).set_exclude_field_names(exclude_field_names).to_string();
	}

	/// Builds a String for a toString method including the given field names.
	/// @param object
	/// The object to "toString".
	/// @param includeFieldNames
	/// {@code null} or empty means all fields are included. All fields are included by default. This method will override the default behavior.
	/// @return The toString value.
	/// @since 3.13.0
	pub fn to_string_include(object: &java::lang::Object, include_field_names: &java::util::Collection) -> java::lang::String {
		return crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder::to_string_include(object, &crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder::to_no_null_string_array(include_field_names));
	}

	/// Builds a String for a toString method including the given field names.
	/// @param object
	/// The object to "toString".
	/// @param includeFieldNames
	/// The field names to include. {@code null} or empty means all fields are included. All fields are included by default. This method will override the default
	/// behavior.
	/// @return The toString value.
	/// @since 3.13.0
	pub fn to_string_include(object: &java::lang::Object, include_field_names: &[java::lang::String]) -> java::lang::String {
		return ReflectionToStringBuilder::new(object).set_include_field_names(include_field_names).to_string();
	}

	pub fn new(object: &java::lang::Object) -> crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder {
		let mut self_ = ReflectionToStringBuilder {
			base: ToStringBuilder::new(object),
			append_statics: false,
			append_transients: false,
			exclude_null_values: false,
			exclude_field_names: null,
			include_field_names: null,
			up_to_class: null,
		};
		self_
	}

	pub fn new(object: &java::lang::Object, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle) -> crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder {
		let mut self_ = ReflectionToStringBuilder {
			base: ToStringBuilder::new(object, style),
			append_statics: false,
			append_transients: false,
			exclude_null_values: false,
			exclude_field_names: null,
			include_field_names: null,
			up_to_class: null,
		};
		self_
	}

	pub fn new(object: &java::lang::Object, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle, buffer: &java::lang::StringBuffer) -> crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder {
		let mut self_ = ReflectionToStringBuilder {
			base: ToStringBuilder::new(object, style, buffer),
			append_statics: false,
			append_transients: false,
			exclude_null_values: false,
			exclude_field_names: null,
			include_field_names: null,
			up_to_class: null,
		};
		self_
	}

	pub fn new<T>(object: T, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle, buffer: &java::lang::StringBuffer, reflect_up_to_class: &java::lang::Class, output_transients: bool, output_statics: bool) /* thrown(java.lang.IllegalArgumentException) */ -> crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder {
		let mut self_ = ReflectionToStringBuilder {
			base: ToStringBuilder::new(object, style, buffer),
			append_statics: false,
			append_transients: false,
			exclude_null_values: false,
			exclude_field_names: null,
			include_field_names: null,
			up_to_class: null,
		};

		self_.set_up_to_class(reflect_up_to_class)?;
		self_.set_append_transients(output_transients);
		self_.set_append_statics(output_statics);
		self_
	}

	pub fn new<T>(object: T, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle, buffer: &java::lang::StringBuffer, reflect_up_to_class: &java::lang::Class, output_transients: bool, output_statics: bool, exclude_null_values: bool) /* thrown(java.lang.IllegalArgumentException) */ -> crate::org::apache::commons::lang3::builder::reflection_to_string_builder::ReflectionToStringBuilder {
		let mut self_ = ReflectionToStringBuilder {
			base: ToStringBuilder::new(object, style, buffer),
			append_statics: false,
			append_transients: false,
			exclude_null_values: false,
			exclude_field_names: null,
			include_field_names: null,
			up_to_class: null,
		};

		self_.set_up_to_class(reflect_up_to_class)?;
		self_.set_append_transients(output_transients);
		self_.set_append_statics(output_statics);
		self_.set_exclude_null_values(exclude_null_values);
		self_
	}
}

impl crate::org::apache::commons::lang3::builder::builder::Builder for ReflectionToStringBuilder {}