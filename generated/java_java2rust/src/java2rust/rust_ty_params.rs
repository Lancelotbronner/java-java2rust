use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use javaparser_core::com::github::javaparser::utils::pair::Pair;
use java::util::ArrayList;
use java::util::List;
use java::util::StringJoiner;

pub struct RustTyParams {
	params: java::util::ArrayList,
	impl_cache: java::lang::String,
	bounds_cache: java::lang::String,
}

impl RustTyParams {
	pub fn new() -> crate::java2rust::rust_ty_params::RustTyParams {
		let mut self_ = RustTyParams {
			params: null,
			impl_cache: null,
			bounds_cache: null,
		};
		self_
	}

	pub fn analyze(&mut self, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		self.analyze(&decl.get_type_parameters(), transpiler);
	}

	fn analyze(&mut self, typarams: &java::util::List, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		for param in typarams {
			let r0 = 'try0: {
				let bounds: StringJoiner = StringJoiner::new("+");
				for bound in param.get_bounds() {
					// T3 (WS5, D13): class bounds (`C extends D` where `D` is a
					// Rust struct/enum) are dropped; interface (trait) bounds and
					// unresolvable bounds are kept (unresolvable ones print in
					// the `/* Java */ ... /**/>` comment form).
					let bt: ResolvedType = bound.get_type();
					if bt.is_reference_type() {
						let r#ref: ResolvedReferenceType = match bt.as_reference_type() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
						let is_trait: bool = r#ref.get_type_declaration().map(ResolvedReferenceTypeDeclaration::isInterface).orElse(false);
						if !is_trait && transpiler.registry.name_of(&r#ref.get_id()) != null {
							continue;
						}
					}
					bounds.add(&match transpiler.typeMapper.describe(bt) {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					});
				}
				self.params.add(Pair::new(&param.get_name(), &bounds.toString()));
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<Throwable>(e) => {
					transpiler.diagnostics.error(&"Cannot resolve the bounds of type parameter '%s': %s".formatted(&param.get_name(), &Diagnostics::reason(e)));
					// A bound has nowhere to put a comment, so the parameter prints unbounded
					// and the report above is where the failed bound goes.
					self.params.add(Pair::new(&param.get_name(), ""));
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		self.impl_cache = self.to_rust_impl();
		self.bounds_cache = self.to_rust_bounds();
	}

	/// /// `struct A<B: C, D>` becomes `<B, D>`
	fn to_rust_impl(&self) -> java::lang::String {
		let params: StringJoiner = StringJoiner::new(", ", "<", ">");
		params.setEmptyValue("");
		for param in self.params {
			params.add(param.a);
		}
		return params.toString();
	}

	/// /// `struct A<B: C, D>` becomes `<B: C, D>`
	fn to_rust_bounds(&self) -> java::lang::String {
		let params: StringJoiner = StringJoiner::new(", ", "<", ">");
		params.setEmptyValue("");
		for param in self.params {
			let sb: StringBuilder = StringBuilder::new();
			sb.append(param.a);
			if !param.b.isEmpty() {
				sb.append(": ");
				sb.append(param.b);
			}
			params.add(&sb.toString());
		}
		return params.toString();
	}

	pub fn to_impl(&mut self) -> java::lang::String {
		if self.impl_cache == null {
			self.impl_cache = self.to_rust_impl();
		}
		return self.impl_cache;
	}

	pub fn to_string(&mut self) -> java::lang::String {
		return self.to_bounds();
	}

	pub fn to_bounds(&mut self) -> java::lang::String {
		if self.bounds_cache == null {
			self.bounds_cache = self.to_rust_bounds();
		}
		return self.bounds_cache;
	}
}