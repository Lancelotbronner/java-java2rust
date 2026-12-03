use javaparser_core::com::github::javaparser::position::Position;
use javaparser_core::com::github::javaparser::range::Range;
use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::import_declaration::ImportDeclaration;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::package_declaration::PackageDeclaration;
use javaparser_core::com::github::javaparser::ast::body;
use javaparser_core::com::github::javaparser::ast::comments::comment::Comment;
use javaparser_core::com::github::javaparser::ast::expr;
use javaparser_core::com::github::javaparser::ast::stmt::throw_stmt::ThrowStmt;
use javaparser_core::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
// use org::jspecify::annotations::NonNull;  // no such package in this run
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util;

pub trait JavaPreanalyzer: crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter {
	/// /// The JavaParser AST drops the `;` that separates an enum's constants
	/// /// from its members; recover it from the source text (a `;` before the
	/// /// next `}` after the last constant).
	//TODO: This is probably not useful?
	fn enum_semicolon(&self, n: &javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration) -> bool;
	/// /// The method a call or a `this`-based write belongs to: the innermost
	/// /// method frame, looking through lambda frames — a closure captures the
	/// /// enclosing `this`, so writing through it mutates that instance.
	fn owner(&self) -> crate::java2rust::function_info::FunctionInfo;
	/// /// D-MUT: whether a method call's receiver is this instance: an implied `this`,
	/// /// an explicit `this`, or a field owned by the enclosing class — a Rust field is
	/// /// stored by value, so mutating through it mutates `self`. A bare name that
	/// /// resolves to a local or a parameter is not `self`.
	fn on_self(&self, n: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr) -> bool;
	/// /// Whether a bare name resolves to a field of the enclosing class.
	fn instance_field(&self, n: &javaparser_core::com::github::javaparser::ast::expr::name_expr::NameExpr) -> bool;
	/// /// Whether a resolved field is reachable through `self`: declared by the
	/// /// enclosing class or held by one of its composed superclasses (a `base` hop
	/// /// per step up the chain) — writing through either mutates the instance.
	fn reachable_field(&self, resolved: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration) -> bool;
	fn get_parent_orphans(&self, item: &crate::java2rust::rust_item::RustItem) -> java::util::List;
	/// /// Marks the enclosing instance mutated (`&self` → `&mut self`).
	fn mutate_instance(&self);
	fn anon_name(&mut self) -> java::lang::String;
}

pub struct JavaPreanalyzer {
	base: crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter,
	transpiler: crate::java2rust::java_transpiler::JavaTranspiler,
	modules: java::util::Stack,
	items: java::util::Stack,
	fields: java::util::Stack,
	functions: java::util::Stack,
	orphan_cursors: java::util::Map,
	source: java::lang::String,
	is_mutable_scope: bool,
	anon_count: i32,
}

impl crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for JavaPreanalyzer {
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
	fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &java::lang::Object) {
		let item: RustItem = self.modules.peek().annotation(&n.get_name_as_string(), n, &n.resolve(), &RustVisibility::r#pub(&n.is_public()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		self.transpiler.registry.register(item);
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for member in n.get_members() {
			if java::lang::instance_of::<AnnotationMemberDeclaration>(member) {
				item.methods.add(AnnotationMemberInfo::new(item, m));
			}
		}
		self.items.push(item);
		self.base.visit(n, arg);
		self.items.pop();
	}
}

impl crate::java2rust::java_preanalyzer::JavaPreanalyzer for JavaPreanalyzer {
	/// /// The JavaParser AST drops the `;` that separates an enum's constants
	/// /// from its members; recover it from the source text (a `;` before the
	/// /// next `}` after the last constant).
	//TODO: This is probably not useful?
	fn enum_semicolon(&self, n: &javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration) -> bool {
		if self.source == null || n.get_entries().is_empty() || !n.get_range().isPresent() {
			return false;
		}
		let range: Range = n.get_range().get();
		let to: i32 = Math::min(&crate::java2rust::java_preanalyzer::JavaPreanalyzer::offset(self.source, range.end), &self.source.length());
		let mut from: i32 = 0;
		let entry: Range = n.get_entries().get_last().get().get_range().orElse(null);
		if entry != null {
			from = Math::min(&crate::java2rust::java_preanalyzer::JavaPreanalyzer::offset(self.source, entry.end), to);
		}
		for i in from..to {
			let c: char = self.source.charAt(i);
			if c == ';' {
				return true;
			}
			if c == '}' {
				return false;
			}
		}
		return false;
	}
	/// /// The method a call or a `this`-based write belongs to: the innermost
	/// /// method frame, looking through lambda frames — a closure captures the
	/// /// enclosing `this`, so writing through it mutates that instance.
	fn owner(&self) -> crate::java2rust::function_info::FunctionInfo {
		let frames: ListIterator = self.functions.listIterator(&self.functions.size());
		while frames.hasPrevious() {
			let info: FunctionInfo = frames.previous();
			if info != null {
				return info;
			}
		}
		unimplemented!();
	}
	/// /// D-MUT: whether a method call's receiver is this instance: an implied `this`,
	/// /// an explicit `this`, or a field owned by the enclosing class — a Rust field is
	/// /// stored by value, so mutating through it mutates `self`. A bare name that
	/// /// resolves to a local or a parameter is not `self`.
	fn on_self(&self, n: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr) -> bool {
		let mut scope: Expression = n.get_scope().orElse(null);
		if scope == null {
			// an implied `this`
			return true;
		}
		while scope != null {
			match scope {
				/* TypePatternExprThisExpr _
				*/  => true,
				/* TypePatternExprSuperExpr _
				*/  => true,
				/* TypePatternExprNameExpr name
				*/  => self.instance_field(name),
				_ => {
				}
			}
			if !(java::lang::instance_of::<FieldAccessExpr>(scope)) {
				return false;
			}
			scope = access.get_scope();
		}
		return false;
	}
	/// /// Whether a bare name resolves to a field of the enclosing class.
	fn instance_field(&self, n: &javaparser_core::com::github::javaparser::ast::expr::name_expr::NameExpr) -> bool {
		let r0 = 'try0: {
			return self.reachable_field(&n.resolve());
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) if java::lang::instance_of::<RuntimeException>(_) || java::lang::instance_of::<StackOverflowError>(_) => {
				return false;
			},
			Err(_) => {
				return false;
			},
			Ok(_) => {
				return self.reachable_field(&n.resolve());
			}
		}
	}
	/// /// Whether a resolved field is reachable through `self`: declared by the
	/// /// enclosing class or held by one of its composed superclasses (a `base` hop
	/// /// per step up the chain) — writing through either mutates the instance.
	fn reachable_field(&self, resolved: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration) -> bool {
		let r0 = 'try0: {
			if !resolved.is_field() {
				return false;
			}
			// receiver of it one.
			if match resolved.as_field() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			}.is_static() {
				return false;
			}
			let item: RustItem = self.items.peek();
			let declaring_id: String = match resolved.as_field() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			}.declaring_type().get_id();
			if Objects::equals(&item.id(), declaring_id) {
				return true;
			}
			for sup in TypeInfo::supers(&match item.resolved.as_class() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			}, self.transpiler) {
				if Objects::equals(&sup.id(), declaring_id) {
					return true;
				}
			}
			return false;
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) if java::lang::instance_of::<RuntimeException>(_) || java::lang::instance_of::<StackOverflowError>(_) => {
				return false;
			},
			Err(_) => {
				return false;
			},
			Ok(_) => {
				return false;
			}
		}
	}
	fn get_parent_orphans(&self, item: &crate::java2rust::rust_item::RustItem) -> java::util::List {
		// orphans (parity with the old per-class rendering).
		if java::lang::instance_of::<ClassOrInterfaceDeclaration>(item.java) {
			return d.get_orphan_comments();
		}
		if java::lang::instance_of::<EnumDeclaration>(item.java) {
			return e.get_orphan_comments();
		}
		return List::of();
	}
	/// /// Marks the enclosing instance mutated (`&self` → `&mut self`).
	fn mutate_instance(&self) {
		let info: FunctionInfo = self.owner();
		if info == null {
			return;
		}
		info.params().mutate_self();
	}
	fn anon_name(&mut self) -> java::lang::String {
		self.anon_count += 1;
		return if self.anon_count == 1 { "Anon" } else { "Anon_%d".formatted(self.anon_count) };
	}
}

impl JavaPreanalyzer {
	pub fn new(transpiler: &crate::java2rust::java_transpiler::JavaTranspiler, module: &crate::java2rust::rust_package::RustPackage, source: &java::lang::String) -> crate::java2rust::java_preanalyzer::JavaPreanalyzer {
		let mut self_ = JavaPreanalyzer {
			base: crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter::new(),
			transpiler: null,
			modules: null,
			items: null,
			fields: null,
			functions: null,
			orphan_cursors: null,
			source: null,
			is_mutable_scope: false,
			anon_count: 0,
		};

		self_.transpiler = transpiler;
		self_.source = source;
		self_.modules.push(module);
		self_
	}

	fn offset(source: &java::lang::String, p: &javaparser_core::com::github::javaparser::position::Position) -> i32 {
		let mut off: i32 = 0;
		let mut line: i32 = 1;
		{
			let mut i: i32 = 0;
			while i < source.length() && line < p.line {
				if source.charAt(i) == '\n' {
					line += 1;
				}
				off = i + 1;
				i += 1;
			}
		}
		return off + p.column - 1;
	}
}

impl crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for JavaPreanalyzer {}