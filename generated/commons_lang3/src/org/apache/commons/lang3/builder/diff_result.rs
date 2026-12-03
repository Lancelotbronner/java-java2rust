use java::util::Collections;
use java::util::Iterator;
use java::util::List;
use java::util::Objects;
use crate::org::apache::commons::lang3::string_utils::StringUtils;

/// A {@link DiffResult} contains a collection of the differences between two
/// {@link Diffable} objects. Typically these differences are displayed using
/// {@link #toString()} method, which returns a string describing the fields that
/// differ between the objects.
/// <p>
/// Use a {@link DiffBuilder} to build a {@link DiffResult} comparing two objects.
/// </p>
/// @param <T> type of the left and right object.
/// @since 3.3
pub struct DiffResult<T> {
	diff_list: java::util::List,
	lhs: T,
	rhs: T,
	style: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle,
	to_string_format: java::lang::String,
}

impl<T> DiffResult {
	pub const OBJECTS_SAME_STRING: java::lang::String = crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;

	fn new(lhs: T, rhs: T, diff_list: &java::util::List, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle, to_string_format: &java::lang::String) -> crate::org::apache::commons::lang3::builder::diff_result::DiffResult {
		let mut self_ = DiffResult {
			diff_list: null,
			lhs: null,
			rhs: null,
			style: null,
			to_string_format: null,
		};

		self_.diffList = Objects::requireNonNull(diff_list, "diffList");
		self_.lhs = Objects::requireNonNull(lhs, "lhs");
		self_.rhs = Objects::requireNonNull(rhs, "rhs");
		self_.style = Objects::requireNonNull(style, "style");
		self_.toStringFormat = Objects::requireNonNull(to_string_format, "toStringFormat");
		self_
	}

	/// Gets an unmodifiable list of {@link Diff}s. The list may be empty if
	/// there were no differences between the objects.
	/// @return an unmodifiable list of {@link Diff}s
	pub fn get_diffs(&self) -> java::util::List {
		return Collections::unmodifiableList(self.diff_list);
	}

	/// Gets the object the right object has been compared to.
	/// @return the left object of the diff
	/// @since 3.10
	pub fn get_left(&self) -> T {
		return self.lhs;
	}

	/// Gets the number of differences between the two objects.
	/// @return the number of differences
	pub fn get_number_of_diffs(&self) -> i32 {
		return self.diff_list.size();
	}

	/// Gets the object the left object has been compared to.
	/// @return the right object of the diff
	/// @since 3.10
	pub fn get_right(&self) -> T {
		return self.rhs;
	}

	/// Gets the style used by the {@link #toString()} method.
	/// @return the style
	pub fn get_to_string_style(&self) -> crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle {
		return self.style;
	}

	/// Returns an iterator over the {@link Diff} objects contained in this list.
	/// @return the iterator
	pub fn iterator(&self) -> java::util::Iterator {
		return self.diff_list.iterator();
	}

	/// Builds a {@link String} description of the differences contained within
	/// this {@link DiffResult}. A {@link ToStringBuilder} is used for each object
	/// and the style of the output is governed by the {@link ToStringStyle}
	/// passed to the constructor.
	/// <p>
	/// If there are no differences stored in this list, the method will return
	/// {@link #OBJECTS_SAME_STRING}. Otherwise, using the example given in
	/// {@link Diffable} and {@link ToStringStyle#SHORT_PREFIX_STYLE}, an output
	/// might be:
	/// </p>
	/// <pre>
	/// Person[name=John Doe,age=32] differs from Person[name=Joe Bloggs,age=26]
	/// </pre>
	/// <p>
	/// This indicates that the objects differ in name and age, but not in
	/// smoking status.
	/// </p>
	/// <p>
	/// To use a different {@link ToStringStyle} for an instance of this class,
	/// use {@link #toString(ToStringStyle)}.
	/// </p>
	/// @return a {@link String} description of the differences.
	pub fn to_string(&self) -> java::lang::String {
		return self.to_string(self.style);
	}

	/// Builds a {@link String} description of the differences contained within
	/// this {@link DiffResult}, using the supplied {@link ToStringStyle}.
	/// @param style
	/// the {@link ToStringStyle} to use when outputting the objects
	/// @return a {@link String} description of the differences.
	pub fn to_string(&self, style: &crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle) -> java::lang::String {
		if self.diff_list.isEmpty() {
			return crate::org::apache::commons::lang3::builder::diff_result::DiffResult::OBJECTS_SAME_STRING;
		}
		/* final */ let lhs_builder: ToStringBuilder = ToStringBuilder::new(self.lhs, style);
		/* final */ let rhs_builder: ToStringBuilder = ToStringBuilder::new(self.rhs, style);
		self.diff_list.forEach(|diff| {
			lhs_builder.append(&diff.get_field_name(), &diff.get_left());
			rhs_builder.append(&diff.get_field_name(), &diff.get_right());
		});
		return String::format(self.to_string_format, &lhs_builder.build(), &rhs_builder.build());
	}
}

impl<T> java::lang::Iterable for DiffResult<T> {}