use java::lang::reflect::Field;
use java::lang::reflect::Modifier;
use java::util::Arrays;
use crate::org::apache::commons::lang3::array_sorter::ArraySorter;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::class_utils::ClassUtils;
use crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils;

/// Assists in implementing {@link Diffable#diff(Object)} methods.
/// <p>
/// All non-static, non-transient fields (including inherited fields) of the objects to diff are discovered using reflection and compared for differences.
/// </p>
/// <p>
/// To use this class, write code as follows:
/// </p>
/// <pre>{@code
/// public class Person implements Diffable<Person> {
/// String name;
/// int age;
/// boolean smoker;
/// ...
/// public DiffResult<Person> diff(Person obj) {
/// // No need for null check, as NullPointerException correct if obj is null
/// return ReflectionDiffBuilder.<Person>builder()
/// .setDiffBuilder(DiffBuilder.<Person>builder()
/// .setLeft(this)
/// .setRight(obj)
/// .setStyle(ToStringStyle.SHORT_PREFIX_STYLE)
/// .build())
/// .setExcludeFieldNames("userName", "password")
/// .build()  // -> ReflectionDiffBuilder
/// .build(); // -> DiffResult
/// }
/// }
/// }</pre>
/// <p>
/// The {@link ToStringStyle} passed to the constructor is embedded in the returned {@link DiffResult} and influences the style of the
/// {@code DiffResult.toString()} method. This style choice can be overridden by calling {@link DiffResult#toString(ToStringStyle)}.
/// </p>
/// <p>
/// See {@link DiffBuilder} for a non-reflection based version of this class.
/// </p>
/// @param <T> type of the left and right object to diff.
/// @see Diffable
/// @see Diff
/// @see DiffResult
/// @see ToStringStyle
/// @see DiffBuilder
/// @since 3.6
pub struct ReflectionDiffBuilder<T> {
	diff_builder: crate::org::apache::commons::lang3::builder::diff_builder::DiffBuilder,
	exclude_field_names: &[java::lang::String],
}

impl<T> ReflectionDiffBuilder {
	/// Constructs a new {@link Builder}.
	/// @param <T> type of the left and right object.
	/// @return a new {@link Builder}.
	/// @since 3.15.0
	pub fn builder<T>() -> crate::org::apache::commons::lang3::builder::reflection_diff_builder::Builder {
		return Builder::new();
	}

	fn to_exclude_field_names(exclude_field_names: &[java::lang::String]) -> &[java::lang::String] {
		if exclude_field_names == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::EMPTY_STRING_ARRAY;
		}
		// clone and remove nulls
		return ArraySorter::sort(&ReflectionToStringBuilder::to_no_null_string_array(exclude_field_names));
	}

	fn new(diff_builder: &crate::org::apache::commons::lang3::builder::diff_builder::DiffBuilder, exclude_field_names: &[java::lang::String]) -> crate::org::apache::commons::lang3::builder::reflection_diff_builder::ReflectionDiffBuilder {
		let mut self_ = ReflectionDiffBuilder {
			diff_builder: null,
			exclude_field_names: null,
		};

		self_.diffBuilder = diff_builder;
		self_.excludeFieldNames = exclude_field_names;
		self_
	}

	pub fn new(left: T, right: T, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle) -> crate::org::apache::commons::lang3::builder::reflection_diff_builder::ReflectionDiffBuilder {
		let mut self_ = ReflectionDiffBuilder::new(&DiffBuilder<T>::builder().set_left(left).set_right(right).set_style(style).build(), null);
		self_
	}

	fn accept(&self, field: &java::lang::reflect::Field) -> bool {
		if field.getName().indexOf(crate::org::apache::commons::lang3::class_utils::ClassUtils::INNER_CLASS_SEPARATOR_CHAR) != -1 {
			return false;
		}
		if Modifier::isTransient(&field.getModifiers()) {
			return false;
		}
		if Modifier::isStatic(&field.getModifiers()) {
			return false;
		}
		if self.excludeFieldNames != null && Arrays::binarySearch(self.excludeFieldNames, &field.getName()) >= 0 {
			// Reject fields from the getExcludeFieldNames list.
			return false;
		}
		return !field.isAnnotationPresent(java::lang::class_of::<DiffExclude>());
	}

	/// Appends fields using reflection.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	fn append_fields(&self, clazz: &java::lang::Class) /* thrown(java.lang.IllegalArgumentException) */ {
		for /* final */ field in FieldUtils::get_all_fields(clazz) {
			if self.accept(field) {
				let r0 = 'try0: {
					self.diff_builder.append(&field.getName(), &self.read_field(field, &self.get_left()), &self.read_field(field, &self.get_right()));
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<IllegalAccessException>(e) => {
						// throw a runtime exception in case the impossible happens.
						break 'try0 Err(IllegalArgumentException::new("Unexpected IllegalAccessException: " + e.getMessage(), e));
					},
					Err(_) => (),
					Ok(_) => (),
				}
			}
		}
	}

	/// {@inheritDoc}
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn build(&self) -> crate::org::apache::commons::lang3::builder::diff_result::DiffResult {
		if self.get_left().equals(&self.get_right()) {
			return self.diff_builder.build();
		}
		self.append_fields(&self.get_left().getClass())?;
		return self.diff_builder.build();
	}

	/// Gets the field names that should be excluded from the diff.
	/// @return the excludeFieldNames.
	/// @since 3.13.0
	pub fn get_exclude_field_names(&self) -> &[java::lang::String] {
		return self.excludeFieldNames.clone();
	}

	fn get_left(&self) -> T {
		return self.diff_builder.get_left();
	}

	fn get_right(&self) -> T {
		return self.diff_builder.get_right();
	}

	/// Reads a {@link Field}, forcing access if needed.
	/// @param field  the field to use.
	/// @param target the object to call on, may be {@code null} for {@code static} fields.
	/// @return the field value.
	/// @throws NullPointerException   if the field is {@code null}.
	/// @throws IllegalAccessException if the field is not made accessible.
	/// @throws SecurityException      if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	fn read_field(&self, field: &java::lang::reflect::Field, target: &java::lang::Object) -> java::lang::Object {
		return FieldUtils::read_field(field, target, true);
	}

	/// Sets the field names to exclude.
	/// @param excludeFieldNames The field names to exclude from the diff or {@code null}.
	/// @return {@code this} instance.
	/// @since 3.13.0
	/// @deprecated Use {@link Builder#setExcludeFieldNames(String[])}.
	pub fn set_exclude_field_names(&mut self, exclude_field_names: &[java::lang::String]) -> crate::org::apache::commons::lang3::builder::reflection_diff_builder::ReflectionDiffBuilder {
		self.excludeFieldNames = crate::org::apache::commons::lang3::builder::reflection_diff_builder::ReflectionDiffBuilder::to_exclude_field_names(exclude_field_names);
		return self;
	}
}

impl<T> crate::org::apache::commons::lang3::builder::builder::Builder for ReflectionDiffBuilder<T> {}

/// Constructs a new instance.
/// @param <T> type of the left and right object.
/// @since 3.15.0
pub struct Builder<T> {
	exclude_field_names: &[java::lang::String],
	diff_builder: crate::org::apache::commons::lang3::builder::diff_builder::DiffBuilder,
}

impl<T> Builder {
	pub fn new() -> crate::org::apache::commons::lang3::builder::reflection_diff_builder::Builder {
		let mut self_ = Builder {
			exclude_field_names: crate::org::apache::commons::lang3::array_utils::ArrayUtils::EMPTY_STRING_ARRAY,
			diff_builder: null,
		};
	// empty
		self_
	}

	/// Builds a new configured {@link ReflectionDiffBuilder}.
	/// @return a new configured {@link ReflectionDiffBuilder}.
	pub fn build(&self) -> crate::org::apache::commons::lang3::builder::reflection_diff_builder::ReflectionDiffBuilder {
		return ReflectionDiffBuilder::new(self.diff_builder, self.exclude_field_names);
	}

	/// Sets the DiffBuilder.
	/// @param diffBuilder the DiffBuilder.
	/// @return {@code this} instance.
	pub fn set_diff_builder(&mut self, diff_builder: &crate::org::apache::commons::lang3::builder::diff_builder::DiffBuilder) -> crate::org::apache::commons::lang3::builder::reflection_diff_builder::Builder {
		self.diffBuilder = diff_builder;
		return self;
	}

	/// Sets field names to exclude from output. Intended for fields like {@code "password"} or {@code "lastModificationDate"}.
	/// @param excludeFieldNames field names to exclude.
	/// @return {@code this} instance.
	pub fn set_exclude_field_names(&mut self, exclude_field_names: &[java::lang::String]) -> crate::org::apache::commons::lang3::builder::reflection_diff_builder::Builder {
		self.excludeFieldNames = crate::org::apache::commons::lang3::builder::reflection_diff_builder::ReflectionDiffBuilder::to_exclude_field_names(exclude_field_names);
		return self;
	}
}