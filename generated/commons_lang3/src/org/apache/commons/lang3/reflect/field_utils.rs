use java::lang::annotation::Annotation;
use java::lang::reflect::AccessibleObject;
use java::lang::reflect::Field;
use java::lang::reflect::Modifier;
use java::util::ArrayList;
use java::util::Collections;
use java::util::List;
use java::util::Objects;
use java::util::stream::Collectors;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::class_utils::ClassUtils;
use crate::org::apache::commons::lang3::java_version::JavaVersion;
use crate::org::apache::commons::lang3::string_utils::StringUtils;
use crate::org::apache::commons::lang3::system_utils::SystemUtils;
use crate::org::apache::commons::lang3::validate::Validate;

/// Utilities for working with {@link Field}s by reflection. Adapted and refactored from the dormant [reflect] Commons
/// sandbox component.
/// <p>
/// The ability is provided to break the scoping restrictions coded by the programmer. This can allow fields to be
/// changed that shouldn't be. This facility should be used with care.
/// </p>
/// @since 2.5
pub struct FieldUtils;

impl FieldUtils {
	/// Gets all fields of the given class and its parents (if any).
	/// @param cls
	/// the {@link Class} to query
	/// @return an array of Fields (possibly empty).
	/// @throws NullPointerException
	/// if the class is {@code null}.
	/// @since 3.2
	pub fn get_all_fields(cls: &java::lang::Class) -> &[java::lang::reflect::Field] {
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::get_all_fields_list(cls).toArray(crate::org::apache::commons::lang3::array_utils::EMPTY_FIELD_ARRAY);
	}

	/// Gets all fields of the given class and its parents (if any).
	/// @param cls
	/// the {@link Class} to query
	/// @return a list of Fields (possibly empty).
	/// @throws NullPointerException
	/// if the class is {@code null}.
	/// @since 3.2
	pub fn get_all_fields_list(cls: &java::lang::Class) -> java::util::List {
		Objects::requireNonNull(cls, "cls");
		/* final */ let all_fields: List = ArrayList::new();
		let mut current_class: Class = cls;
		while current_class != null {
			Collections::addAll(all_fields, &current_class.getDeclaredFields());
			current_class = current_class.getSuperclass();
		}
		return all_fields;
	}

	/// Gets an accessible {@link Field} by name respecting scope. Only the specified class will be considered.
	/// @param cls
	/// the {@link Class} to reflect, must not be {@code null}
	/// @param fieldName
	/// the field name to obtain.
	/// @return the Field object.
	/// @throws NullPointerException
	/// if the class is {@code null}.
	/// @throws IllegalArgumentException
	/// if the field name is {@code null}, blank, or empty.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn get_declared_field(cls: &java::lang::Class, field_name: &java::lang::String) -> java::lang::reflect::Field {
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::get_declared_field(cls, field_name, false);
	}

	/// Gets an accessible {@link Field} by name, breaking scope if requested. Only the specified class will be
	/// considered.
	/// @param cls
	/// the {@link Class} to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @param forceAccess
	/// whether to break scope restrictions using the
	/// {@link AccessibleObject#setAccessible(boolean)} method. {@code false} will only
	/// match {@code public} fields.
	/// @return the Field object
	/// @throws NullPointerException
	/// if the class is {@code null}.
	/// @throws IllegalArgumentException
	/// if the field name is {@code null}, blank, or empty.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn get_declared_field(cls: &java::lang::Class, field_name: &java::lang::String, force_access: bool) -> java::lang::reflect::Field {
		Objects::requireNonNull(cls, "cls");
		Validate::is_true(&StringUtils::is_not_blank(field_name), "The field name must not be blank/empty")?;
		let r0 = 'try0: {
			// only consider the specified class by using getDeclaredField()
			/* final */ let field: Field = cls.getDeclaredField(field_name);
			if !MemberUtils::is_accessible(field) {
				if !force_access {
					unimplemented!();
				}
				field.setAccessible(true);
			}
			return field;
			break 'try0 Ok(());
		};
		match r0 {
			Err(ignored) if java::lang::instance_of::<NoSuchFieldException>(ignored) => {// ignore
			},
			Err(_) => (),
			Ok(_) => {
				return field;
			}
		}
		unimplemented!();
	}

	/// Gets an accessible {@link Field} by name respecting scope. Superclasses/interfaces will be considered.
	/// @param cls
	/// the {@link Class} to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @return the Field object.
	/// @throws NullPointerException
	/// if the class is {@code null}.
	/// @throws IllegalArgumentException
	/// if the field name is {@code null}, blank, or empty
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn get_field(cls: &java::lang::Class, field_name: &java::lang::String) -> java::lang::reflect::Field {
		return MemberUtils::set_accessible_workaround(&crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::get_field(cls, field_name, false));
	}

	/// Gets an accessible {@link Field} by name, breaking scope if requested. Superclasses/interfaces will be
	/// considered.
	/// @param cls
	/// the {@link Class} to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @param forceAccess
	/// whether to break scope restrictions using the
	/// {@link AccessibleObject#setAccessible(boolean)} method. {@code false} will only
	/// match {@code public} fields.
	/// @return the Field object.
	/// @throws NullPointerException if the class is {@code null}.
	/// @throws IllegalArgumentException if the field name is blank or empty or is matched at multiple places
	/// in the inheritance hierarchy.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn get_field(cls: &java::lang::Class, field_name: &java::lang::String, force_access: bool) -> java::lang::reflect::Field {
		Objects::requireNonNull(cls, "cls");
		Validate::is_true(&StringUtils::is_not_blank(field_name), "The field name must not be blank/empty")?;
		// check up the superclass hierarchy
		{
			let mut acls: Class = cls;
			while acls != null {
				let r0 = 'try0: {
					/* final */ let field: Field = acls.getDeclaredField(field_name);
					// and it returns accurate results
					if !MemberUtils::is_public(field) {
						if !force_access {
							continue;
						}
						field.setAccessible(true);
					}
					return field;
					break 'try0 Ok(());
				};
				match r0 {
					Err(ignored) if java::lang::instance_of::<NoSuchFieldException>(ignored) => {// ignore
					},
					Err(_) => (),
					Ok(_) => {
						return field;
					}
				}
				acls = acls.getSuperclass();
			}
		}
		// check the public interface case. This must be manually searched for
		// incase there is a public supersuperclass field hidden by a private/package
		// superclass field.
		let mut r#match: Field = null;
		for /* final */ class1 in ClassUtils::get_all_interfaces(cls) {
			let r1 = 'try1: {
				/* final */ let test: Field = class1.getField(field_name);
				if let Err(e) = Validate::is_true(r#match == null, "Reference to field %s is ambiguous relative to %s; a matching field exists on two or more implemented interfaces.", field_name, cls) {
					return Err(e);
				};
				r#match = test;
				break 'try1 Ok(());
			};
			match r1 {
				Err(ignored) if java::lang::instance_of::<NoSuchFieldException>(ignored) => {// ignore
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		return r#match;
	}

	/// Gets all fields of the given class and its parents (if any) that are annotated with the given annotation.
	/// @param cls
	/// the {@link Class} to query.
	/// @param annotationCls
	/// the {@link Annotation} that must be present on a field to be matched.
	/// @return a list of Fields (possibly empty).
	/// @throws NullPointerException
	/// if the class or annotation are {@code null}.
	/// @since 3.4
	pub fn get_fields_list_with_annotation(cls: &java::lang::Class, annotation_cls: &java::lang::Class) -> java::util::List {
		Objects::requireNonNull(annotation_cls, "annotationCls");
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::get_all_fields_list(cls).stream().filter(|field| field.getAnnotation(annotation_cls) != null).collect(&Collectors::toList());
	}

	/// Gets all fields of the given class and its parents (if any) that are annotated with the given annotation.
	/// @param cls
	/// the {@link Class} to query.
	/// @param annotationCls
	/// the {@link Annotation} that must be present on a field to be matched
	/// @return an array of Fields (possibly empty).
	/// @throws NullPointerException
	/// if the class or annotation are {@code null}.
	/// @since 3.4
	pub fn get_fields_with_annotation(cls: &java::lang::Class, annotation_cls: &java::lang::Class) -> &[java::lang::reflect::Field] {
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::get_fields_list_with_annotation(cls, annotation_cls).toArray(crate::org::apache::commons::lang3::array_utils::EMPTY_FIELD_ARRAY);
	}

	/// Reads the named {@code public} {@link Field}. Only the class of the specified object will be considered.
	/// @param target
	/// the object to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @return the value of the field.
	/// @throws NullPointerException
	/// if {@code target} is {@code null}.
	/// @throws IllegalArgumentException
	/// if {@code fieldName} is {@code null}, blank or empty, or could not be found.
	/// @throws IllegalAccessException
	/// if the named field is not {@code public}
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn read_declared_field(target: &java::lang::Object, field_name: &java::lang::String) -> java::lang::Object {
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::read_declared_field(target, field_name, false);
	}

	/// Gets a {@link Field} value by name. Only the class of the specified object will be considered.
	/// @param target
	/// the object to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @param forceAccess
	/// whether to break scope restrictions using the
	/// {@link AccessibleObject#setAccessible(boolean)} method. {@code false} will only
	/// match public fields.
	/// @return the Field object.
	/// @throws NullPointerException
	/// if {@code target} is {@code null}.
	/// @throws IllegalArgumentException
	/// if {@code fieldName} is {@code null}, blank or empty, or could not be found.
	/// @throws IllegalAccessException
	/// if the field is not made accessible.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn read_declared_field(target: &java::lang::Object, field_name: &java::lang::String, force_access: bool) -> java::lang::Object {
		Objects::requireNonNull(target, "target");
		/* final */ let cls: Class = target.getClass();
		/* final */ let field: Field = crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::get_declared_field(cls, field_name, force_access)?;
		Validate::is_true(field != null, "Cannot locate declared field %s.%s", cls, field_name)?;
		// already forced access above, don't repeat it here:
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::read_field(field, target, false);
	}

	/// Gets the value of a {@code static} {@link Field} by name. The field must be {@code public}. Only the specified
	/// class will be considered.
	/// @param cls
	/// the {@link Class} to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @return the value of the field.
	/// @throws NullPointerException
	/// if the class is {@code null}, or the field could not be found.
	/// @throws IllegalArgumentException
	/// if the field name is {@code null}, blank, empty, or is not {@code static}.
	/// @throws IllegalAccessException
	/// if the field is not accessible
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn read_declared_static_field(cls: &java::lang::Class, field_name: &java::lang::String) -> java::lang::Object {
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::read_declared_static_field(cls, field_name, false);
	}

	/// Gets the value of a {@code static} {@link Field} by name. Only the specified class will be considered.
	/// @param cls
	/// the {@link Class} to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @param forceAccess
	/// whether to break scope restrictions using the
	/// {@link AccessibleObject#setAccessible(boolean)} method. {@code false} will only
	/// match {@code public} fields.
	/// @return the Field object
	/// @throws NullPointerException
	/// if the class is {@code null}, or the field could not be found.
	/// @throws IllegalArgumentException
	/// if the field name is blank or empty, is not {@code static}.
	/// @throws IllegalAccessException
	/// if the field is not made accessible
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn read_declared_static_field(cls: &java::lang::Class, field_name: &java::lang::String, force_access: bool) -> java::lang::Object {
		/* final */ let field: Field = crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::get_declared_field(cls, field_name, force_access)?;
		Validate::not_null(field, "Cannot locate declared field %s.%s", &cls.getName(), field_name);
		// already forced access above, don't repeat it here:
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::read_static_field(field, false);
	}

	/// Reads an accessible {@link Field}.
	/// @param field
	/// the field to use.
	/// @param target
	/// the object to call on, may be {@code null} for {@code static} fields.
	/// @return the field value
	/// @throws NullPointerException
	/// if the field is {@code null}.
	/// @throws IllegalAccessException
	/// if the field is not accessible.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn read_field(field: &java::lang::reflect::Field, target: &java::lang::Object) -> java::lang::Object {
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::read_field(field, target, false);
	}

	/// Reads a {@link Field}.
	/// @param field
	/// the field to use.
	/// @param target
	/// the object to call on, may be {@code null} for {@code static} fields.
	/// @param forceAccess
	/// whether to break scope restrictions using the
	/// {@link AccessibleObject#setAccessible(boolean)} method.
	/// @return the field value
	/// @throws NullPointerException
	/// if the field is {@code null}.
	/// @throws IllegalAccessException
	/// if the field is not made accessible.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn read_field(field: &java::lang::reflect::Field, target: &java::lang::Object, force_access: bool) -> java::lang::Object {
		Objects::requireNonNull(field, "field");
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::set_accessible(field, force_access).get(target);
	}

	/// Reads the named {@code public} {@link Field}. Superclasses will be considered.
	/// @param target
	/// the object to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @return the value of the field.
	/// @throws NullPointerException
	/// if the target is {@code null}.
	/// @throws IllegalArgumentException
	/// if the field name is {@code null}, blank, empty, or could not be found.
	/// @throws IllegalAccessException
	/// if the named field is not {@code public}.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn read_field(target: &java::lang::Object, field_name: &java::lang::String) -> java::lang::Object {
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::read_field(target, field_name, false);
	}

	/// Reads the named {@link Field}. Superclasses will be considered.
	/// @param target
	/// the object to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @param forceAccess
	/// whether to break scope restrictions using the
	/// {@link AccessibleObject#setAccessible(boolean)} method. {@code false} will only
	/// match {@code public} fields.
	/// @return the field value
	/// @throws NullPointerException
	/// if {@code target} is {@code null}.
	/// @throws IllegalArgumentException
	/// if the field name is {@code null}, blank, empty, or could not be found.
	/// @throws IllegalAccessException
	/// if the named field is not made accessible.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn read_field(target: &java::lang::Object, field_name: &java::lang::String, force_access: bool) -> java::lang::Object {
		Objects::requireNonNull(target, "target");
		/* final */ let cls: Class = target.getClass();
		/* final */ let field: Field = crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::get_field(cls, field_name, force_access)?;
		Validate::is_true(field != null, "Cannot locate field %s on %s", field_name, cls)?;
		// already forced access above, don't repeat it here:
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::read_field(field, target, false)?;
	}

	/// Reads the named {@code public static} {@link Field}. Superclasses will be considered.
	/// @param cls
	/// the {@link Class} to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @return the value of the field.
	/// @throws NullPointerException
	/// if the class is {@code null}, or the field could not be found.
	/// @throws IllegalArgumentException
	/// if the field name is {@code null}, blank or empty, or is not {@code static}.
	/// @throws IllegalAccessException
	/// if the field is not accessible.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn read_static_field(cls: &java::lang::Class, field_name: &java::lang::String) -> java::lang::Object {
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::read_static_field(cls, field_name, false);
	}

	/// Reads the named {@code static} {@link Field}. Superclasses will be considered.
	/// @param cls
	/// the {@link Class} to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @param forceAccess
	/// whether to break scope restrictions using the
	/// {@link AccessibleObject#setAccessible(boolean)} method. {@code false} will only
	/// match {@code public} fields.
	/// @return the Field object.
	/// @throws NullPointerException
	/// if the class is {@code null}, or the field could not be found.
	/// @throws IllegalArgumentException
	/// if the field name is {@code null}, blank or empty, or is not {@code static}.
	/// @throws IllegalAccessException
	/// if the field is not made accessible.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn read_static_field(cls: &java::lang::Class, field_name: &java::lang::String, force_access: bool) -> java::lang::Object {
		/* final */ let field: Field = crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::get_field(cls, field_name, force_access)?;
		Validate::not_null(field, "Cannot locate field '%s' on %s", field_name, cls);
		// already forced access above, don't repeat it here:
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::read_static_field(field, false);
	}

	/// Reads an accessible {@code static} {@link Field}.
	/// @param field
	/// to read.
	/// @return the field value.
	/// @throws NullPointerException
	/// if the field is {@code null}.
	/// @throws IllegalArgumentException
	/// if the field is not {@code static}.
	/// @throws IllegalAccessException
	/// if the field is not accessible
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn read_static_field(field: &java::lang::reflect::Field) -> java::lang::Object {
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::read_static_field(field, false);
	}

	/// Reads a static {@link Field}.
	/// @param field
	/// to read.
	/// @param forceAccess
	/// whether to break scope restrictions using the
	/// {@link AccessibleObject#setAccessible(boolean)} method.
	/// @return the field value.
	/// @throws NullPointerException
	/// if the field is {@code null}.
	/// @throws IllegalArgumentException
	/// if the field is not {@code static}.
	/// @throws IllegalAccessException
	/// if the field is not made accessible.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn read_static_field(field: &java::lang::reflect::Field, force_access: bool) -> java::lang::Object {
		Objects::requireNonNull(field, "field");
		Validate::is_true(&MemberUtils::is_static(field), "The field '%s' is not static", &field.getName())?;
		return crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::read_field(field, null as Object, force_access)?;
	}

	/// Removes the final modifier from a {@link Field}.
	/// @param field
	/// to remove the final modifier.
	/// @throws NullPointerException
	/// if the field is {@code null}.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	/// @since 3.2
	pub fn remove_final_modifier(field: &java::lang::reflect::Field) /* thrown(java.lang.UnsupportedOperationException) */ {
		crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::remove_final_modifier(field, true)?;
	}

	/// Removes the final modifier from a {@link Field}.
	/// @param field
	/// to remove the final modifier.
	/// @param forceAccess
	/// whether to break scope restrictions using the
	/// {@link AccessibleObject#setAccessible(boolean)} method. {@code false} will only
	/// match {@code public} fields.
	/// @throws NullPointerException
	/// if the field is {@code null}.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	/// @deprecated As of Java 12, we can no longer drop the {@code final} modifier, thus
	/// rendering this method obsolete. The JDK discussion about this change can be found
	/// here: https://mail.openjdk.java.net/pipermail/core-libs-dev/2018-November/056486.html
	/// @since 3.3
	pub fn remove_final_modifier(field: &java::lang::reflect::Field, force_access: bool) /* thrown(java.lang.UnsupportedOperationException) */ {
		Objects::requireNonNull(field, "field");
		let r0 = 'try0: {
			if Modifier::isFinal(&field.getModifiers()) {
				// Do all JREs implement Field with a private ivar called "modifiers"?
				/* final */ let modifiers_field: Field = java::lang::class_of::<Field>().getDeclaredField("modifiers");
				/* final */ let do_force_access: bool = force_access && !modifiers_field.isAccessible();
				if do_force_access {
					modifiers_field.setAccessible(true);
				}
				let r1 = 'try1: {
					modifiers_field.setInt(field, field.getModifiers() & !Modifier::FINAL);
					break 'try1 Ok(());
				};
				match r1 {
					Err(_) => (),
					Ok(_) => (),
				}
				if do_force_access {
					modifiers_field.setAccessible(false);
				}

			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<NoSuchFieldException>(e) || java::lang::instance_of::<IllegalAccessException>(e) => {
				if SystemUtils::is_java_version_at_least(crate::org::apache::commons::lang3::java_version::JavaVersion::Java12) {
					break 'try1 Err(UnsupportedOperationException::new("In java 12+ final cannot be removed.", e));
				}
			// else no exception is thrown because we can modify final.
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}

	fn set_accessible(field: &java::lang::reflect::Field, force_access: bool) -> java::lang::reflect::Field {
		if force_access && !field.isAccessible() {
			field.setAccessible(true);
		} else {
			MemberUtils::set_accessible_workaround(field);
		}
		return field;
	}

	/// Writes a {@code public} {@link Field}. Only the specified class will be considered.
	/// @param target
	/// the object to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @param value
	/// the new value.
	/// @throws NullPointerException
	/// if {@code target} is {@code null}.
	/// @throws IllegalArgumentException
	/// if {@code fieldName} is {@code null}, blank or empty, or could not be found,
	/// or {@code value} is not assignable.
	/// @throws IllegalAccessException
	/// if the field is not made accessible
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn write_declared_field(target: &java::lang::Object, field_name: &java::lang::String, value: &java::lang::Object) /* thrown(java.lang.IllegalAccessException) */ {
		crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::write_declared_field(target, field_name, value, false);
	}

	/// Writes a {@code public} {@link Field}. Only the specified class will be considered.
	/// @param target
	/// the object to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @param value
	/// the new value.
	/// @param forceAccess
	/// whether to break scope restrictions using the
	/// {@link AccessibleObject#setAccessible(boolean)} method. {@code false} will only
	/// match {@code public} fields.
	/// @throws IllegalArgumentException
	/// if {@code fieldName} is {@code null}, blank or empty, or could not be found,
	/// or {@code value} is not assignable
	/// @throws IllegalAccessException
	/// if the field is not made accessible
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn write_declared_field(target: &java::lang::Object, field_name: &java::lang::String, value: &java::lang::Object, force_access: bool) /* thrown(java.lang.IllegalAccessException | java.lang.IllegalArgumentException) */ {
		Objects::requireNonNull(target, "target");
		/* final */ let cls: Class = target.getClass();
		/* final */ let field: Field = crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::get_declared_field(cls, field_name, force_access)?;
		Validate::is_true(field != null, "Cannot locate declared field %s.%s", &cls.getName(), field_name)?;
		// already forced access above, don't repeat it here:
		crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::write_field(field, target, value, false);
	}

	/// Writes a named {@code public static} {@link Field}. Only the specified class will be considered.
	/// @param cls
	/// {@link Class} on which the field is to be found.
	/// @param fieldName
	/// to write.
	/// @param value
	/// the new value.
	/// @throws NullPointerException
	/// if {@code cls} is {@code null} or the field cannot be located.
	/// @throws IllegalArgumentException
	/// if the field name is {@code null}, blank, empty, not {@code static}, or {@code value} is not assignable.
	/// @throws IllegalAccessException
	/// if the field is not {@code public} or is {@code final}
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn write_declared_static_field(cls: &java::lang::Class, field_name: &java::lang::String, value: &java::lang::Object) /* thrown(java.lang.IllegalAccessException) */ {
		crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::write_declared_static_field(cls, field_name, value, false);
	}

	/// Writes a named {@code static} {@link Field}. Only the specified class will be considered.
	/// @param cls
	/// {@link Class} on which the field is to be found.
	/// @param fieldName
	/// to write
	/// @param value
	/// the new value.
	/// @param forceAccess
	/// whether to break scope restrictions using the {@code AccessibleObject#setAccessible(boolean)} method.
	/// {@code false} will only match {@code public} fields.
	/// @throws NullPointerException
	/// if {@code cls} is {@code null} or the field cannot be located.
	/// @throws IllegalArgumentException
	/// if the field name is {@code null}, blank, empty, not {@code static}, or {@code value} is not assignable.
	/// @throws IllegalAccessException
	/// if the field is not made accessible or is {@code final}
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn write_declared_static_field(cls: &java::lang::Class, field_name: &java::lang::String, value: &java::lang::Object, force_access: bool) /* thrown(java.lang.IllegalAccessException | java.lang.IllegalArgumentException) */ {
		/* final */ let field: Field = crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::get_declared_field(cls, field_name, force_access)?;
		Validate::not_null(field, "Cannot locate declared field %s.%s", &cls.getName(), field_name);
		// already forced access above, don't repeat it here:
		crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::write_field(field, null as Object, value, false);
	}

	/// Writes an accessible {@link Field}.
	/// @param field
	/// to write.
	/// @param target
	/// the object to call on, may be {@code null} for {@code static} fields.
	/// @param value
	/// the new value.
	/// @throws NullPointerException
	/// if the field is {@code null}.
	/// @throws IllegalArgumentException
	/// if {@code value} is not assignable.
	/// @throws IllegalAccessException
	/// if the field is not accessible or is {@code final}.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn write_field(field: &java::lang::reflect::Field, target: &java::lang::Object, value: &java::lang::Object) /* thrown(java.lang.IllegalAccessException) */ {
		crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::write_field(field, target, value, false);
	}

	/// Writes a {@link Field}.
	/// @param field
	/// to write.
	/// @param target
	/// the object to call on, may be {@code null} for {@code static} fields
	/// @param value
	/// the new value.
	/// @param forceAccess
	/// whether to break scope restrictions using the
	/// {@link AccessibleObject#setAccessible(boolean)} method. {@code false} will only
	/// match {@code public} fields.
	/// @throws NullPointerException
	/// if the field is {@code null}.
	/// @throws IllegalArgumentException
	/// if {@code value} is not assignable.
	/// @throws IllegalAccessException
	/// if the field is not made accessible or is {@code final}
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn write_field(field: &java::lang::reflect::Field, target: &java::lang::Object, value: &java::lang::Object, force_access: bool) /* thrown(java.lang.IllegalAccessException) */ {
		Objects::requireNonNull(field, "field");
		crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::set_accessible(field, force_access).set(target, value);
	}

	/// Writes a {@code public} {@link Field}. Superclasses will be considered.
	/// @param target
	/// the object to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @param value
	/// the new value.
	/// @throws NullPointerException
	/// if {@code target} is {@code null}.
	/// @throws IllegalArgumentException
	/// if {@code fieldName} is {@code null}, blank, empty, or could not be found,
	/// or {@code value} is not assignable.
	/// @throws IllegalAccessException
	/// if the field is not accessible.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn write_field(target: &java::lang::Object, field_name: &java::lang::String, value: &java::lang::Object) /* thrown(java.lang.IllegalAccessException) */ {
		crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::write_field(target, field_name, value, false);
	}

	/// Writes a {@link Field}. Superclasses will be considered.
	/// @param target
	/// the object to reflect, must not be {@code null}.
	/// @param fieldName
	/// the field name to obtain.
	/// @param value
	/// the new value.
	/// @param forceAccess
	/// whether to break scope restrictions using the
	/// {@link AccessibleObject#setAccessible(boolean)} method. {@code false} will only
	/// match {@code public} fields.
	/// @throws NullPointerException
	/// if {@code target} is {@code null}.
	/// @throws IllegalArgumentException
	/// if {@code fieldName} is {@code null}, blank, empty, or could not be found,
	/// or {@code value} is not assignable.
	/// @throws IllegalAccessException
	/// if the field is not made accessible.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn write_field(target: &java::lang::Object, field_name: &java::lang::String, value: &java::lang::Object, force_access: bool) /* thrown(java.lang.IllegalAccessException | java.lang.IllegalArgumentException) */ {
		Objects::requireNonNull(target, "target");
		/* final */ let cls: Class = target.getClass();
		/* final */ let field: Field = crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::get_field(cls, field_name, force_access)?;
		Validate::is_true(field != null, "Cannot locate declared field %s.%s", &cls.getName(), field_name)?;
		// already forced access above, don't repeat it here:
		crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::write_field(field, target, value, false)?;
	}

	/// Writes a named {@code public static} {@link Field}. Superclasses will be considered.
	/// @param cls
	/// {@link Class} on which the field is to be found.
	/// @param fieldName
	/// to write.
	/// @param value
	/// the new value.
	/// @throws NullPointerException
	/// if {@code target} is {@code null}.
	/// @throws IllegalArgumentException
	/// if {@code fieldName} is {@code null}, blank or empty, the field cannot be located or is
	/// not {@code static}, or {@code value} is not assignable.
	/// @throws IllegalAccessException
	/// if the field is not {@code public} or is {@code final}
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn write_static_field(cls: &java::lang::Class, field_name: &java::lang::String, value: &java::lang::Object) /* thrown(java.lang.IllegalAccessException) */ {
		crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::write_static_field(cls, field_name, value, false);
	}

	/// Writes a named {@code static} {@link Field}. Superclasses will be considered.
	/// @param cls
	/// {@link Class} on which the field is to be found.
	/// @param fieldName
	/// to write.
	/// @param value
	/// the new value.
	/// @param forceAccess
	/// whether to break scope restrictions using the
	/// {@link AccessibleObject#setAccessible(boolean)} method. {@code false} will only
	/// match {@code public} fields.
	/// @throws NullPointerException
	/// if {@code cls} is {@code null} or the field cannot be located.
	/// @throws IllegalArgumentException
	/// if {@code fieldName} is {@code null}, blank or empty, the field not {@code static}, or {@code value} is not assignable.
	/// @throws IllegalAccessException
	/// if the field is not made accessible or is {@code final}.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn write_static_field(cls: &java::lang::Class, field_name: &java::lang::String, value: &java::lang::Object, force_access: bool) /* thrown(java.lang.IllegalAccessException | java.lang.IllegalArgumentException) */ {
		/* final */ let field: Field = crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::get_field(cls, field_name, force_access)?;
		Validate::not_null(field, "Cannot locate field %s on %s", field_name, cls);
		// already forced access above, don't repeat it here:
		crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::write_static_field(field, value, false);
	}

	/// Writes a {@code public static} {@link Field}.
	/// @param field
	/// to write.
	/// @param value
	/// the new value.
	/// @throws NullPointerException
	/// if the field is {@code null}.
	/// @throws IllegalArgumentException
	/// if the field is not {@code static}, or {@code value} is not assignable.
	/// @throws IllegalAccessException
	/// if the field is not {@code public} or is {@code final}.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn write_static_field(field: &java::lang::reflect::Field, value: &java::lang::Object) /* thrown(java.lang.IllegalAccessException) */ {
		crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::write_static_field(field, value, false);
	}

	/// Writes a static {@link Field}.
	/// @param field
	/// to write.
	/// @param value
	/// the new value.
	/// @param forceAccess
	/// whether to break scope restrictions using the
	/// {@link AccessibleObject#setAccessible(boolean)} method. {@code false} will only
	/// match {@code public} fields.
	/// @throws NullPointerException
	/// if the field is {@code null}.
	/// @throws IllegalArgumentException
	/// if the field is not {@code static}, or {@code value} is not assignable.
	/// @throws IllegalAccessException
	/// if the field is not made accessible or is {@code final}
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn write_static_field(field: &java::lang::reflect::Field, value: &java::lang::Object, force_access: bool) /* thrown(java.lang.IllegalAccessException | java.lang.IllegalArgumentException) */ {
		Objects::requireNonNull(field, "field");
		Validate::is_true(&MemberUtils::is_static(field), "The field %s.%s is not static", &field.getDeclaringClass().getName(), &field.getName())?;
		crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils::write_field(field, null as Object, value, force_access)?;
	}

	pub fn new() -> crate::org::apache::commons::lang3::reflect::field_utils::FieldUtils {
		let mut self_ = FieldUtils;
	// empty
		self_
	}
}