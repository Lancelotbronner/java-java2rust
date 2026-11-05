use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::logic::functional_interface_logic::FunctionalInterfaceLogic;
use javaparser_core::com::github::javaparser::resolution::model::lambda_argument_type_placeholder::LambdaArgumentTypePlaceholder;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::null_type::NullType;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::lang::reflect::Method;
use java::lang::reflect::Proxy;
use java::util;
use java::util::stream::Collectors;
use java::util::stream::Stream;
// use javassist::CtClass;  // no such package in this run
// use javassist::CtField;  // no such package in this run
// use javassist::NotFoundException;  // no such package in this run
// use javassist::bytecode::AccessFlag;  // no such package in this run
// use javassist::bytecode::BadBytecode;  // no such package in this run
// use javassist::bytecode::SignatureAttribute;  // no such package in this run

/// @author Federico Tomassetti
pub struct JavassistTypeDeclarationAdapter {
	ct_class: /* Java */ CtClass,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	type_declaration: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration,
}

impl JavassistTypeDeclarationAdapter {
	const JDK_ANNOTATION_CLASS_NAME: java::lang::String = "java.lang.annotation.Annotation";

	// init {  // Rust has no static initializer
	// 	// Try to resolve the JDK annotation type method
	// 	let r0 = 'try0: {
	// 		let clazz: Class = Class::forName(crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_type_declaration_adapter::JavassistTypeDeclarationAdapter::JDK_ANNOTATION_CLASS_NAME);
	// 		crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_type_declaration_adapter::JDK_ANNOTATION_TYPE_METHOD = clazz.getMethod("annotationType", null as [Class; _]);
	// 		break 'try0 Ok(());
	// 	};
	// 	match r0 {
	// 		Err(ignored) if java::lang::instance_of::<Exception>(ignored) => {// Probably not JDK5+
	// 		},
	// 		Err(_) => (),
	// 		Ok(_) => (),
	// 	}
	// }

	pub fn get_super_class(&self) -> java::util::Optional {
		let r0 = 'try0: {
			if "java.lang.Object".equals(&self.ct_class.get_class_file().get_name()) {
				// If this is java.lang.Object, ignore the presence of any superclass (preventing any infinite loops).
				return Optional::empty();
			}
			if self.ct_class.get_generic_signature() == null {
				// If it is absent, then no further work is needed and we can return a reference type without generics.
				return Optional::of(ReferenceTypeImpl::new(&match self.type_solver.solve_type(&JavassistUtils::internal_name_to_canonical_name(&self.ct_class.get_class_file().get_superclass())) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}));
			}
			let class_signature: SignatureAttribute.ClassSignature = SignatureAttribute.to_class_signature(&self.ct_class.get_generic_signature());
			return Optional::of_nullable(&JavassistUtils::signature_type_to_type(&class_signature.get_super_class(), self.type_solver, self.type_declaration).as_reference_type());
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<BadBytecode>(e) => {
				break 'try0 Err(RuntimeException::new(e));
			},
			Err(_) => (),
			Ok(_) => {
				return Optional::of_nullable(&JavassistUtils::signature_type_to_type(&class_signature.get_super_class(), self.type_solver, self.type_declaration).as_reference_type());
			}
		}
	}

	pub fn get_interfaces(&self) -> java::util::List {
		return self.get_interfaces(false)?;
	}

	fn get_interfaces(&self, accept_incomplete_list: bool) -> java::util::List {
		let interfaces: List = ArrayList::new();
		let r0 = 'try0: {
			if self.ct_class.get_generic_signature() == null {
				for interface_type in self.ct_class.get_class_file().get_interfaces() {
					let r1 = 'try1: {
						let declaration: ResolvedReferenceTypeDeclaration = match self.type_solver.solve_type(&JavassistUtils::internal_name_to_canonical_name(interface_type)) {
							Err(e) => break 'try1 Err(e),
							Ok(s) => s,
						};
						interfaces.add(ReferenceTypeImpl::new(declaration));
						break 'try1 Ok(());
					};
					match r1 {
						Err(e) if java::lang::instance_of::<UnsolvedSymbolException>(e) => {
							if !accept_incomplete_list {
								break 'try1 Err(e);
							}
						},
						Err(_) => (),
						Ok(_) => (),
					}
				}
			} else {
				let class_signature: SignatureAttribute.ClassSignature = SignatureAttribute.to_class_signature(&self.ct_class.get_generic_signature());
				for interface_type in class_signature.get_interfaces() {
					let r1 = 'try1: {
						interfaces.add(&JavassistUtils::signature_type_to_type(interface_type, self.type_solver, self.type_declaration).as_reference_type());
						break 'try1 Ok(());
					};
					match r1 {
						Err(e) if java::lang::instance_of::<UnsolvedSymbolException>(e) => {
							if !accept_incomplete_list {
								break 'try1 Err(e);
							}
						},
						Err(_) => (),
						Ok(_) => (),
					}
				}
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<BadBytecode>(e) => {
				break 'try0 Err(RuntimeException::new(e));
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return interfaces;
	}

	pub fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List {
		let ancestors: List = ArrayList::new();
		let r0 = 'try0: {
			match self.get_super_class() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			}.ifPresent(|super_class| ancestors.add(super_class));
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<UnsolvedSymbolException>(e) => {
				if !accept_incomplete_list {
					break 'try0 Err(e);
				}
			},
			Err(_) => (),
			Ok(_) => (),
		}
		ancestors.addAll(&self.get_interfaces(accept_incomplete_list)?);
		return ancestors;
	}

	pub fn get_declared_methods(&self) -> java::util::Set {
		return Arrays::stream(&self.ct_class.get_declared_methods()).filter(|m| ((m.get_method_info().get_access_flags() & AccessFlag.BRIDGE) == 0) && ((m.get_method_info().get_access_flags() & AccessFlag.SYNTHETIC) == 0)).map(|m| JavassistMethodDeclaration::new(m, self.type_solver)).collect(&Collectors::toSet());
	}

	pub fn get_constructors(&self) -> java::util::List {
		return Arrays::stream(&self.ct_class.get_constructors()).filter(|m| (m.get_method_info().get_access_flags() & AccessFlag.SYNTHETIC) == 0).map(|m| JavassistConstructorDeclaration::new(m, self.type_solver)).collect(&Collectors::toList());
	}

	pub fn get_declared_fields(&self) -> java::util::List {
		let fields: List = ArrayList::new();
		// First consider fields declared on this class
		for field in self.ct_class.get_declared_fields() {
			fields.add(JavassistFieldDeclaration::new(field, self.type_solver));
		}
		// Then consider fields inherited from ancestors
		for ancestor in self.type_declaration.get_all_ancestors() {
			ancestor.get_type_declaration().ifPresent(|ancestor_type_declaration| {
				fields.addAll(&ancestor_type_declaration.get_all_fields());
			});
		}
		return fields;
	}

	/*
	     * Returns a set of the declared annotation on this type
	     */
	pub fn get_declared_annotations(&self) -> java::util::Set {
		let r0 = 'try0: {
			let annotations: [Object; _] = self.ct_class.get_annotations();
			return Stream::of(annotations).map(|annotation| self.get_annotation_type(annotation)).filter(|annotation_type| annotation_type != null).map(|annotation_type| match self.type_solver.solve_type(annotation_type) {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			}).map(|rrtd| match rrtd.as_annotation() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			}).collect(&Collectors::toSet());
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<ClassNotFoundException>(e) => {// There is nothing to do except returns an empty set
			},
			Err(_) => (),
			Ok(_) => {
				return Stream::of(annotations).map(|annotation| self.get_annotation_type(annotation)).filter(|annotation_type| annotation_type != null).map(|annotation_type| match self.type_solver.solve_type(annotation_type) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}).map(|rrtd| match rrtd.as_annotation() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}).collect(&Collectors::toSet());
			}
		}
		return Collections::EMPTY_SET;
	}

	fn get_annotation_type(&self, annotation: &java::lang::Object) -> java::lang::String {
		let mut type_name: String = null;
		let r0 = 'try0: {
			let annotation_class: Class = Proxy::getInvocationHandler(annotation).invoke(annotation, crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_type_declaration_adapter::JDK_ANNOTATION_TYPE_METHOD, null) as Class;
			type_name = annotation_class.getTypeName();
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<Throwable>(e) => {},
			Err(_) => (),
			Ok(_) => (),
		}
		return type_name;
	}

	pub fn get_type_parameters(&self) -> java::util::List {
		if null == self.ct_class.get_generic_signature() {
			return Collections::emptyList();
		}
		let r0 = 'try0: {
			let class_signature: SignatureAttribute.ClassSignature = SignatureAttribute.to_class_signature(&self.ct_class.get_generic_signature());
			return Arrays<SignatureAttribute.TypeParameter>::stream(&class_signature.get_parameters()).map(|tp| JavassistTypeParameter::new(tp, &JavassistFactory::to_type_declaration(self.ct_class, self.type_solver), self.type_solver)).collect(&Collectors::toList());
			break 'try0 Ok(());
		};
		match r0 {
			Err(bad_bytecode) if java::lang::instance_of::<BadBytecode>(bad_bytecode) => {
				break 'try0 Err(RuntimeException::new(bad_bytecode));
			},
			Err(_) => (),
			Ok(_) => {
				return Arrays<SignatureAttribute.TypeParameter>::stream(&class_signature.get_parameters()).map(|tp| JavassistTypeParameter::new(tp, &JavassistFactory::to_type_declaration(self.ct_class, self.type_solver), self.type_solver)).collect(&Collectors::toList());
			}
		}
	}

	pub fn container_type(&self) -> java::util::Optional {
		let r0 = 'try0: {
			return if self.ct_class.get_declaring_class() == null { Optional::empty() } else { Optional::of(&JavassistFactory::to_type_declaration(&self.ct_class.get_declaring_class(), self.type_solver)) };
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<NotFoundException>(e) => {
				break 'try0 Err(RuntimeException::new(e));
			},
			Err(_) => (),
			Ok(_) => {
				return if self.ct_class.get_declaring_class() == null { Optional::empty() } else { Optional::of(&JavassistFactory::to_type_declaration(&self.ct_class.get_declaring_class(), self.type_solver)) };
			}
		}
	}

	pub fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if java::lang::instance_of::<NullType>(r#type) {
			return true;
		}
		if java::lang::instance_of::<LambdaArgumentTypePlaceholder>(r#type) {
			return self.is_functional_interface();
		}
		if r#type.is_array() {
			return false;
		}
		if r#type.is_primitive() {
			return false;
		}
		if r#type.describe().equals(&self.type_declaration.get_qualified_name()) {
			return true;
		}
		if java::lang::instance_of::<ReferenceTypeImpl>(r#type) {
			let other_type_declaration: ReferenceTypeImpl = r#type as ReferenceTypeImpl;
			if other_type_declaration.get_type_declaration().isPresent() {
				return other_type_declaration.get_type_declaration().get().can_be_assigned_to(self.type_declaration);
			}
		}
		return false;
	}

	pub fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool {
		return self.is_assignable_by(ReferenceTypeImpl::new(other));
	}

	fn is_functional_interface(&self) -> bool {
		return FunctionalInterfaceLogic::get_functional_method(self.type_declaration).isPresent();
	}

	/// Get the nested classes.
	/// <br>
	/// {@code class Foo { class Bar {} }
	/// In the example above we expect the nested types for {@code Foo} to be {@code Bar}.
	/// @return The nested classes.
	pub fn internal_types(&self) -> java::util::Set {
		let r0 = 'try0: {
			return Stream::of(&self.ct_class.get_nested_classes()).map(|clazz| JavassistFactory::to_type_declaration(clazz, self.type_solver)).collect(&Collectors::toSet());
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<NotFoundException>(e) => {
				// This should never happen, since the nested type is defined in the current class
				break 'try0 Err(UnsupportedOperationException::new("Please report this issue at https://github.com/javaparser/javaparser/issues/new/choose", e));
			},
			Err(_) => (),
			Ok(_) => {
				return Stream::of(&self.ct_class.get_nested_classes()).map(|clazz| JavassistFactory::to_type_declaration(clazz, self.type_solver)).collect(&Collectors::toSet());
			}
		}
	}
}

static JDK_ANNOTATION_TYPE_METHOD: java::lang::reflect::Method = null;