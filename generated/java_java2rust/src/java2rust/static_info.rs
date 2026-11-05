use javaparser_core::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr;
use javaparser_core::com::github::javaparser::ast::expr::cast_expr::CastExpr;
use javaparser_core::com::github::javaparser::ast::expr::expression::Expression;
use javaparser_core::com::github::javaparser::ast::expr::field_access_expr::FieldAccessExpr;
use javaparser_core::com::github::javaparser::ast::expr::literal_expr::LiteralExpr;
use javaparser_core::com::github::javaparser::ast::expr::name_expr::NameExpr;
use javaparser_core::com::github::javaparser::ast::expr::unary_expr::UnaryExpr;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
// use org::jspecify::annotations::NonNull;  // no such package in this run
// use org::jspecify::annotations::Nullable;  // no such package in this run

/// /// A static field, stored on its {@link VariableDeclarator} node.
pub struct StaticInfo {
	visibility: crate::java2rust::rust_visibility::RustVisibility,
	name: java::lang::String,
	id: java::lang::String,
	java: javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator,
	resolved: javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration,
	java_final: bool,
	rust_type: java::lang::String,
	rust_initializer: java::lang::String,
	is_const: bool,
	promoted: java::lang::Boolean,
}

impl StaticInfo {
	fn new(field: &javaparser_core::com::github::javaparser::ast::body::field_declaration::FieldDeclaration, declarator: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) /* thrown(java.lang.UnsupportedOperationException) */ -> crate::java2rust::static_info::StaticInfo {
		let mut self_ = StaticInfo {
			visibility: null,
			name: null,
			id: null,
			java: null,
			resolved: null,
			java_final: false,
			rust_type: null,
			rust_initializer: null,
			is_const: false,
			promoted: null,
		};

		self_.visibility = RustVisibility::r#pub(&field.is_public());
		self_.name = declarator.get_name_as_string();
		self_.java_final = field.is_final();
		//TODO: Pass other modifiers from FieldDeclaration
		self_.java = declarator;
		self_.resolved = declarator.resolve().as_field()?;
		self_.rust_type = declarator.get_type_as_string();
		self_.id = self_.resolved.declaring_type().get_id() + "." + declarator.get_name_as_string();
		self_
	}

	pub fn analyze(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		self.rustType = self.describe_type(transpiler);
		if self.java.get_initializer().isPresent() {
			// An array static is declared `&[T]`, so its initializer prints as a reference
			// (cf. RustVisitor's `sliceSite`).
			self.rustInitializer = transpiler.describe(&self.java.get_initializer().get(), &self.rust_type.startsWith("&["));
		}
		self.isConst = self.promotable(transpiler);
	}

	/// /// The static's type in Rust. javaparser converts a field type's arguments recursively
	/// /// and throws when one of them is unknown, so the solver's answer is taken inside a
	/// /// catch: the run keeps going, the crate is still generated, and the field falls back
	/// /// to the type as printed from the AST.
	fn describe_type(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> java::lang::String {
		let r0 = 'try0: {
			return match transpiler.typeMapper.describe(&self.resolved.get_type()) {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<Throwable>(e) => {
				transpiler.diagnostics.error(&"Cannot resolve the declared type of this static field: %s".formatted(&Diagnostics::reason(e)), self.java);
				return transpiler.typeMapper.describe(&self.java.get_type());
			},
			Err(_) => {
				return transpiler.typeMapper.describe(&self.java.get_type());
			},
			Ok(_) => {
				return match transpiler.typeMapper.describe(&self.resolved.get_type()) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			}
		}
	}

	/// /// D-CONST: whether this static may be promoted to a Rust `const`: Java declared it
	/// /// `final` and its initializer is a compile-time constant. The answer is cached; while
	/// /// it is being computed this static counts as not constant, which breaks cycles between
	/// /// initializers that refer to each other.
	fn promotable(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> bool {
		if self.promoted != null {
			return self.promoted;
		}
		self.promoted = Boolean::FALSE;
		/* final */ let initializer: Expression = self.java.get_initializer().orElse(null);
		self.promoted = self.java_final && initializer != null && crate::java2rust::static_info::StaticInfo::constant(initializer, transpiler);
		return self.promoted;
	}

	/// /// D-CONST: whether an expression is a compile-time constant: literals combined by
	/// /// operators and casts, plus references to another constant static — own code through
	/// /// the {@link NameRegistry}, the JDK through D-JDK (the assumed `java` crate holds a
	/// /// primitive static as a const, e.g. `Integer.MAX_VALUE`).
	fn constant(expr: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> bool {
		if java::lang::instance_of::<LiteralExpr>(expr) {
			return true;
		}
		if java::lang::instance_of::<BinaryExpr>(expr) {
			return crate::java2rust::static_info::StaticInfo::constant(&b.get_left(), transpiler) && crate::java2rust::static_info::StaticInfo::constant(&b.get_right(), transpiler);
		}
		// ++/-- are side effects, so they cannot take part in a constant.
		if java::lang::instance_of::<UnaryExpr>(expr) {
			return (u.get_operator() == UnaryExpr::Operator::PLUS || u.get_operator() == UnaryExpr::Operator::MINUS || u.get_operator() == UnaryExpr::Operator::LOGICAL_COMPLEMENT || u.get_operator() == UnaryExpr::Operator::BITWISE_COMPLEMENT) && crate::java2rust::static_info::StaticInfo::constant(&u.get_expression(), transpiler);
		}
		if java::lang::instance_of::<CastExpr>(expr) {
			return crate::java2rust::static_info::StaticInfo::constant(&c.get_expression(), transpiler);
		}
		/* final */ let field: ResolvedFieldDeclaration = crate::java2rust::static_info::StaticInfo::field_declaration(expr);
		if field == null {
			return false;
		}
		/* final */ let declaring: String = field.declaring_type().get_id();
		if transpiler.typeMapper.is_jdk(declaring) {
			return field.get_type().is_primitive();
		}
		/* final */ let item: RustItem = transpiler.registry.item(declaring);
		if item == null {
			return false;
		}
		for other in item.statics {
			if other.name.equals(&field.get_name()) {
				return other.promotable(transpiler);
			}
		}
		return false;
	}

	/// /// The field a {@link NameExpr} or {@link FieldAccessExpr} resolves to, null for anything
	/// /// else (a local, an enum constant, an unsolved name).
	fn field_declaration(expr: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration {
		let r0 = 'try0: {
			let mut value: ResolvedValueDeclaration = null;
			if java::lang::instance_of::<FieldAccessExpr>(expr) {
				value = f.resolve();
			}else if java::lang::instance_of::<NameExpr>(expr) {
				value = n.resolve();
			}
			if value == null || !value.is_field() {
				unimplemented!();
			}
			return match value.as_field() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<Throwable>(t) => {
				unimplemented!();
			},
			Err(_) => {
				unimplemented!();
			},
			Ok(_) => {
				return match value.as_field() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			}
		}
	}

	pub fn to_string(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append(self.visibility);
		sb.append(if self.is_const { "const " } else { "static " });
		sb.append(self.name);
		sb.append(": ");
		sb.append(self.rust_type);
		if self.rust_initializer != null {
			sb.append(" = ");
			sb.append(self.rust_initializer);
		}
		sb.append(";");
		return sb.toString();
	}
}