use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedTypeParametrizable;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use javaparser_core::com::github::javaparser::utils::Pair;
use java::util::ArrayList;
use java::util::List;
use java::util::StringJoiner;

pub struct RustTyParams {
	params: /* Java */ java::util::ArrayList /**/,
	impl_cache: String,
	bounds_cache: String,
}

impl RustTyParams {
	pub fn new() -> java2rust::rust_ty_params::RustTyParams {}

	pub fn analyze(&self, decl: &com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
		self.analyze(&decl.get_type_parameters(), transpiler);
	}

	fn analyze(&mut self, typarams: Vec<com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration>, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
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
						let ref_: ResolvedReferenceType = match bt.as_reference_type() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
						let is_trait: bool = ref_.get_type_declaration().map(ResolvedReferenceTypeDeclaration::isInterface).orElse(false);
						if !is_trait && transpiler.registry.name_of(&ref_.get_id()) != null {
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
				Err(e @ Throwable) => {
					System::err.println(e);
					self.params.add(Pair::new(&param.get_name(), &"/* %s */".formatted(&e.getMessage())));
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		self.impl_cache = self.to_rust_impl();
		self.bounds_cache = self.to_rust_bounds();
	}

	/// /// `struct A<B: C, D>` becomes `<B, D>`
	fn to_rust_impl(&self) -> String {
		let params: StringJoiner = StringJoiner::new(", ", "<", ">");
		params.setEmptyValue("");
		for param in self.params {
			params.add(param.a);
		}
		return params.toString();
	}

	/// /// `struct A<B: C, D>` becomes `<B: C, D>`
	fn to_rust_bounds(&self) -> String {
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

	pub fn to_impl(&mut self) -> String {
		if self.impl_cache == null {
			self.impl_cache = self.to_rust_impl();
		}
		return self.impl_cache;
	}

	pub fn to_string(&self) -> String {
		return self.to_bounds();
	}

	pub fn to_bounds(&mut self) -> String {
		if self.bounds_cache == null {
			self.bounds_cache = self.to_rust_bounds();
		}
		return self.bounds_cache;
	}
}