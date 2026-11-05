use java::lang::reflect::Array;
use java::util::Collection;
use java::util::Map;

/// Works with {@link ToStringBuilder} to create a {@code toString}.
/// <p>This class is intended to be used as a singleton.
/// There is no need to instantiate a new style each time.
/// Simply instantiate the class once, customize the values as required, and
/// store the result in a public static final variable for the rest of the
/// program to access.</p>
/// @since 1.0
pub trait StandardToStringStyle: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle {}

pub struct StandardToStringStyle {
	base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle,
}

impl crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle for StandardToStringStyle {
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
		self.append_field_end(buffer, field_name);
	}
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name.
	/// @param value     the value to add to the {@code toString}.
	fn append(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) {
		self.append_field_start(buffer, field_name);
		self.append_detail(buffer, field_name, value);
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
	fn append_content_end(&self, buffer: &java::lang::StringBuffer) { buffer.append(&self.get_content_end()) }
	/// Appends to the {@code toString} the content start.
	/// @param buffer the {@link StringBuffer} to populate.
	fn append_content_start(&self, buffer: &java::lang::StringBuffer) { buffer.append(&self.get_content_start()) }
	/// Appends to the {@code toString} an {@link Object} value that has been detected to participate in a cycle. This implementation will print the standard
	/// string value of the value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended
	/// @param value     the value to add to the {@code toString}, not {@code null}.
	/// @since 2.2
	fn append_cyclic_object(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: &java::lang::Object) { ObjectUtils::identity_to_string(buffer, value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} a {@code boolean} value.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param value     the value to add to the {@code toString}.
	fn append_detail(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, value: bool) { buffer.append(value) }
	/// Appends to the {@code toString} the end of data indicator.
	/// @param buffer the {@link StringBuffer} to populate.
	/// @param object the {@link Object} to build a {@code toString} for.
	fn append_end(&self, buffer: &java::lang::StringBuffer, object: &java::lang::Object) {
		if !self.is_field_separator_at_end() {
			self.remove_last_field_separator(buffer);
		}
		self.append_content_end(buffer);
		crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::unregister(object);
	}
	/// Appends to the {@code toString} the field end.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	fn append_field_end(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String) { self.append_field_separator(buffer) }
	/// Appends to the {@code toString} the field separator.
	/// @param buffer the {@link StringBuffer} to populate.
	fn append_field_separator(&self, buffer: &java::lang::StringBuffer) { buffer.append(&self.get_field_separator()) }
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
	fn append_null_text(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String) { buffer.append(&self.get_null_text()) }
	/// Appends to the {@code toString} the start of data indicator.
	/// @param buffer the {@link StringBuffer} to populate.
	/// @param object the {@link Object} to build a {@code toString} for.
	fn append_start(&self, buffer: &java::lang::StringBuffer, object: &java::lang::Object) {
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
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[bool]) { self.append_summary_size(buffer, field_name, array.length) }
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[bool]) { self.append_summary_size(buffer, field_name, array.length) }
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[bool]) { self.append_summary_size(buffer, field_name, array.length) }
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[bool]) { self.append_summary_size(buffer, field_name, array.length) }
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[bool]) { self.append_summary_size(buffer, field_name, array.length) }
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[bool]) { self.append_summary_size(buffer, field_name, array.length) }
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[bool]) { self.append_summary_size(buffer, field_name, array.length) }
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[bool]) { self.append_summary_size(buffer, field_name, array.length) }
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[bool]) { self.append_summary_size(buffer, field_name, array.length) }
	/// Appends to the {@code toString} a summary of a {@code boolean} array.
	/// @param buffer    the {@link StringBuffer} to populate.
	/// @param fieldName the field name, typically not used as already appended.
	/// @param array     the array to add to the {@code toString}, not {@code null}.
	fn append_summary(&self, buffer: &java::lang::StringBuffer, field_name: &java::lang::String, array: &[bool]) { self.append_summary_size(buffer, field_name, array.length) }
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
	fn append_super(&self, buffer: &java::lang::StringBuffer, super_to_string: &java::lang::String) { self.append_to_string(buffer, super_to_string) }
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
	fn append_to_string(&self, buffer: &java::lang::StringBuffer, to_string: &java::lang::String) {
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
	/// @return the current array end text
	fn get_array_end(&self) -> java::lang::String { self.base.get_array_end() }
	/// Gets the array separator text.
	/// @return the current array separator text
	fn get_array_separator(&self) -> java::lang::String { self.base.get_array_separator() }
	/// Gets the array start text.
	/// @return the current array start text
	fn get_array_start(&self) -> java::lang::String { self.base.get_array_start() }
	/// Gets the content end text.
	/// @return the current content end text
	fn get_content_end(&self) -> java::lang::String { self.base.get_content_end() }
	/// Gets the content start text.
	/// @return the current content start text
	fn get_content_start(&self) -> java::lang::String { self.base.get_content_start() }
	/// Gets the field name value separator text.
	/// @return the current field name value separator text
	fn get_field_name_value_separator(&self) -> java::lang::String { self.base.get_field_name_value_separator() }
	/// Gets the field separator text.
	/// @return the current field separator text
	fn get_field_separator(&self) -> java::lang::String { self.base.get_field_separator() }
	/// Gets the text to output when {@code null} found.
	/// @return the current text to output when {@code null} found
	fn get_null_text(&self) -> java::lang::String { self.base.get_null_text() }
	/// Gets the short class name for a class.
	/// <p>
	/// The short class name is the class name excluding the package name.
	/// </p>
	/// @param cls the {@link Class} to get the short name of.
	/// @return the short name.
	fn get_short_class_name(&self, cls: &java::lang::Class) -> java::lang::String { ClassUtils::get_short_class_name(cls) }
	/// Gets the end text to output when a {@link Collection},
	/// {@link Map} or {@link Array} size is output.
	/// <p>This is output after the size value.</p>
	/// @return the current end of size text
	fn get_size_end_text(&self) -> java::lang::String { self.base.get_size_end_text() }
	/// Gets the text to output when a {@link Collection},
	/// {@link Map} or {@link Array} size is output.
	/// <p>This is output before the size value.</p>
	/// @return the current start of size text
	fn get_size_start_text(&self) -> java::lang::String { self.base.get_size_start_text() }
	/// Gets the end text to output when an {@link Object} is
	/// output in summary mode.
	/// <p>This is output after the size value.</p>
	/// @return the current end of summary text
	fn get_summary_object_end_text(&self) -> java::lang::String { self.base.get_summary_object_end_text() }
	/// Gets the start text to output when an {@link Object} is
	/// output in summary mode.
	/// <p>This is output before the size value.</p>
	/// @return the current start of summary text
	fn get_summary_object_start_text(&self) -> java::lang::String { self.base.get_summary_object_start_text() }
	/// Gets whether to output array content detail.
	/// @return the current array content detail setting
	fn is_array_content_detail(&self) -> bool { self.base.is_array_content_detail() }
	/// Gets whether to use full detail when the caller doesn't
	/// specify.
	/// @return the current defaultFullDetail flag
	fn is_default_full_detail(&self) -> bool { self.base.is_default_full_detail() }
	/// Gets whether the field separator should be added at the end
	/// of each buffer.
	/// @return fieldSeparatorAtEnd flag
	/// @since 2.0
	fn is_field_separator_at_end(&self) -> bool { self.base.is_field_separator_at_end() }
	/// Gets whether the field separator should be added at the start
	/// of each buffer.
	/// @return the fieldSeparatorAtStart flag
	/// @since 2.0
	fn is_field_separator_at_start(&self) -> bool { self.base.is_field_separator_at_start() }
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
	/// Gets whether to use the class name.
	/// @return the current useClassName flag
	fn is_use_class_name(&self) -> bool { self.base.is_use_class_name() }
	/// Gets whether to use the field names passed in.
	/// @return the current useFieldNames flag
	fn is_use_field_names(&self) -> bool { self.base.is_use_field_names() }
	/// Gets whether to use the identity hash code.
	/// @return the current useIdentityHashCode flag
	fn is_use_identity_hash_code(&self) -> bool { self.base.is_use_identity_hash_code() }
	/// Gets whether to output short or long class names.
	/// @return the current useShortClassName flag
	/// @since 2.0
	fn is_use_short_class_name(&self) -> bool { self.base.is_use_short_class_name() }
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
		if crate::org::apache::commons::lang3::strings::Strings::CS.ends_with(buffer, &self.get_field_separator()) {
			buffer.setLength(buffer.length() - self.get_field_separator().length());
		}
	}
	/// Sets whether to output array content detail.
	/// @param arrayContentDetail  the new arrayContentDetail flag
	fn set_array_content_detail(&mut self, array_content_detail: bool) { self.base.set_array_content_detail(array_content_detail) }
	/// Sets the array end text.
	/// <p>{@code null} is accepted, but will be converted
	/// to an empty String.</p>
	/// @param arrayEnd  the new array end text
	fn set_array_end(&mut self, array_end: &java::lang::String) { self.base.set_array_end(array_end) }
	/// Sets the array separator text.
	/// <p>{@code null} is accepted, but will be converted
	/// to an empty String.</p>
	/// @param arraySeparator  the new array separator text
	fn set_array_separator(&mut self, array_separator: &java::lang::String) { self.base.set_array_separator(array_separator) }
	/// Sets the array start text.
	/// <p>{@code null} is accepted, but will be converted
	/// to an empty String.</p>
	/// @param arrayStart  the new array start text
	fn set_array_start(&mut self, array_start: &java::lang::String) { self.base.set_array_start(array_start) }
	/// Sets the content end text.
	/// <p>{@code null} is accepted, but will be converted
	/// to an empty String.</p>
	/// @param contentEnd  the new content end text
	fn set_content_end(&mut self, content_end: &java::lang::String) { self.base.set_content_end(content_end) }
	/// Sets the content start text.
	/// <p>{@code null} is accepted, but will be converted
	/// to an empty String.</p>
	/// @param contentStart  the new content start text
	fn set_content_start(&mut self, content_start: &java::lang::String) { self.base.set_content_start(content_start) }
	/// Sets whether to use full detail when the caller doesn't
	/// specify.
	/// @param defaultFullDetail  the new defaultFullDetail flag
	fn set_default_full_detail(&mut self, default_full_detail: bool) { self.base.set_default_full_detail(default_full_detail) }
	/// Sets the field name value separator text.
	/// <p>{@code null} is accepted, but will be converted
	/// to an empty String.</p>
	/// @param fieldNameValueSeparator  the new field name value separator text
	fn set_field_name_value_separator(&mut self, field_name_value_separator: &java::lang::String) { self.base.set_field_name_value_separator(field_name_value_separator) }
	/// Sets the field separator text.
	/// <p>{@code null} is accepted, but will be converted
	/// to an empty String.</p>
	/// @param fieldSeparator  the new field separator text
	fn set_field_separator(&mut self, field_separator: &java::lang::String) { self.base.set_field_separator(field_separator) }
	/// Sets whether the field separator should be added at the end
	/// of each buffer.
	/// @param fieldSeparatorAtEnd  the fieldSeparatorAtEnd flag
	/// @since 2.0
	fn set_field_separator_at_end(&mut self, field_separator_at_end: bool) { self.base.set_field_separator_at_end(field_separator_at_end) }
	/// Sets whether the field separator should be added at the start
	/// of each buffer.
	/// @param fieldSeparatorAtStart  the fieldSeparatorAtStart flag
	/// @since 2.0
	fn set_field_separator_at_start(&mut self, field_separator_at_start: bool) { self.base.set_field_separator_at_start(field_separator_at_start) }
	/// Sets the text to output when {@code null} found.
	/// <p>{@code null} is accepted, but will be converted
	/// to an empty String.</p>
	/// @param nullText  the new text to output when {@code null} found
	fn set_null_text(&mut self, null_text: &java::lang::String) { self.base.set_null_text(null_text) }
	/// Sets the end text to output when a {@link Collection},
	/// {@link Map} or {@link Array} size is output.
	/// <p>This is output after the size value.</p>
	/// <p>{@code null} is accepted, but will be converted
	/// to an empty String.</p>
	/// @param sizeEndText  the new end of size text
	fn set_size_end_text(&mut self, size_end_text: &java::lang::String) { self.base.set_size_end_text(size_end_text) }
	/// Sets the start text to output when a {@link Collection},
	/// {@link Map} or {@link Array} size is output.
	/// <p>This is output before the size value.</p>
	/// <p>{@code null} is accepted, but will be converted to
	/// an empty String.</p>
	/// @param sizeStartText  the new start of size text
	fn set_size_start_text(&mut self, size_start_text: &java::lang::String) { self.base.set_size_start_text(size_start_text) }
	/// Sets the end text to output when an {@link Object} is
	/// output in summary mode.
	/// <p>This is output after the size value.</p>
	/// <p>{@code null} is accepted, but will be converted to
	/// an empty String.</p>
	/// @param summaryObjectEndText  the new end of summary text
	fn set_summary_object_end_text(&mut self, summary_object_end_text: &java::lang::String) { self.base.set_summary_object_end_text(summary_object_end_text) }
	/// Sets the start text to output when an {@link Object} is
	/// output in summary mode.
	/// <p>This is output before the size value.</p>
	/// <p>{@code null} is accepted, but will be converted to
	/// an empty String.</p>
	/// @param summaryObjectStartText  the new start of summary text
	fn set_summary_object_start_text(&mut self, summary_object_start_text: &java::lang::String) { self.base.set_summary_object_start_text(summary_object_start_text) }
	/// Sets whether to use the class name.
	/// @param useClassName  the new useClassName flag
	fn set_use_class_name(&mut self, use_class_name: bool) { self.base.set_use_class_name(use_class_name) }
	/// Sets whether to use the field names passed in.
	/// @param useFieldNames  the new useFieldNames flag
	fn set_use_field_names(&mut self, use_field_names: bool) { self.base.set_use_field_names(use_field_names) }
	/// Sets whether to use the identity hash code.
	/// @param useIdentityHashCode  the new useIdentityHashCode flag
	fn set_use_identity_hash_code(&mut self, use_identity_hash_code: bool) { self.base.set_use_identity_hash_code(use_identity_hash_code) }
	/// Sets whether to output short or long class names.
	/// @param useShortClassName  the new useShortClassName flag
	/// @since 2.0
	fn set_use_short_class_name(&mut self, use_short_class_name: bool) { self.base.set_use_short_class_name(use_short_class_name) }
}

impl crate::org::apache::commons::lang3::builder::standard_to_string_style::StandardToStringStyle for StandardToStringStyle {

}

impl StandardToStringStyle {
	const serialVersionUID: i64 = 1;

	pub fn new() -> crate::org::apache::commons::lang3::builder::standard_to_string_style::StandardToStringStyle {
		let mut self_ = StandardToStringStyle {
			base: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::new(),
		};
		self_
	}
}

impl java::io::Serializable for StandardToStringStyle {}