use javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration;
use javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration;
use javaparser_core::com::github::javaparser::ast::body::record_declaration::RecordDeclaration;
use javaparser_core::com::github::javaparser::ast::comments::comment::Comment;
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util::ArrayList;
use java::util::List;
use java::util::StringJoiner;

/// /// Renders Rust items from the analysis data attached to their Java AST
/// /// nodes. Reads cached data only — never calls {@code transpiler.describe}.
pub struct RustRender;

impl RustRender {
	fn new() -> crate::java2rust::rust_render::RustRender {
		let mut self_ = RustRender;
		self_
	}

	pub fn render(item: &crate::java2rust::rust_item::RustItem) -> java::lang::String {
		if java::lang::instance_of::<ClassOrInterfaceDeclaration>(item.java) {
			return if d.is_interface() { crate::java2rust::rust_render::RustRender::render_trait(item) } else { crate::java2rust::rust_render::RustRender::render_class(item) };
		}
		if java::lang::instance_of::<EnumDeclaration>(item.java) {
			return crate::java2rust::rust_render::RustRender::render_enum(item);
		}
		if java::lang::instance_of::<RecordDeclaration>(item.java) {
			return crate::java2rust::rust_render::RustRender::render_record(item);
		}
		if java::lang::instance_of::<AnnotationDeclaration>(item.java) {
			// its `@interface` header declares no supertrait and no type parameter.
			return crate::java2rust::rust_render::RustRender::render_trait(item);
		}
		if item.anon != null {
			return crate::java2rust::rust_render::RustRender::render_anon(item);
		}
		return Err(IllegalStateException::new(&"No Java node for item %s".formatted(item.name)));
	}

	fn render_trait(item: &crate::java2rust::rust_item::RustItem) -> java::lang::String {
		return crate::java2rust::rust_render::RustRender::render_trait(item.name, item.visibility, item.info.supertraits, item.info.typeParams, item.fields, item.methods, &item.java.get_comment().orElse(null), false);
	}

	fn render_class(item: &crate::java2rust::rust_item::RustItem) -> java::lang::String {
		let info: TypeInfo = item.info;
		let sb: StringBuilder = StringBuilder::new();
		sb.append(&crate::java2rust::rust_render::RustRender::comment_prefix(&item.java.get_comment().orElse(null)));
		if info.ownTrait != null {
			sb.append(info.ownTrait).append("\n\n");
		}
		sb.append(item.visibility);
		sb.append("struct ");
		sb.append(item.name);
		sb.append(info.typarams);
		if item.fields.isEmpty() {
			sb.append(';');
		}else {
			sb.append(" {\n");
			for field in item.fields {
				sb.append('\t');
				sb.append(field);
				sb.append(",\n");
			}
			sb.append('}');
		}
		// Chain impl-for blocks: after the struct, before the inherent impl.
		for block in info.traitImpls {
			sb.append("\n\n").append(block);
		}
		let r#impl: StringJoiner = StringJoiner::new("\n\n", &"\n\nimpl%s %s {\n".formatted(info.typarams, item.name), "\n}");
		r#impl.setEmptyValue("");
		// D-CONST: promoted constants belong to the impl; a `static` global does not
		// exist inside `impl` at all, so it is rendered after the item.
		let globals: List = ArrayList::new();
		for field in item.statics {
			if field.isConst {
				r#impl.add("\t" + RustItem::reindent(&field.to_string()));
			}else {globals.add(&field.to_string());
			}
		}
		for method in item.methods {
			// Own-trait instance methods live in the impl-for blocks.
			if info.ownTrait == null || !(java::lang::instance_of::<MethodInfo>(method) && !m.java.is_static()) {
				r#impl.add("\t" + RustItem::reindent(&method.toString()));
			}
		}
		sb.append(r#impl);
		sb.append(&crate::java2rust::rust_render::RustRender::render_impls(info));
		for global in globals {
			sb.append("\n\n").append(global);
		}
		return sb.toString();
	}

	fn render_enum(item: &crate::java2rust::rust_item::RustItem) -> java::lang::String {
		let info: TypeInfo = item.info;
		let sb: StringBuilder = StringBuilder::new();
		sb.append(&crate::java2rust::rust_render::RustRender::comment_prefix(&item.java.get_comment().orElse(null)));
		sb.append(item.visibility);
		sb.append("enum ");
		sb.append(item.name);
		if info.constants.isEmpty() {
			sb.append(';');
			return sb.toString();
		}
		let rust_methods: List = ArrayList::new();
		for method in item.methods {
			if java::lang::instance_of::<MethodInfo>(method) {
				rust_methods.add(m);
			}
		}
		// WS7: the impl block holds the enum's methods only when every one of
		// them has a valid Rust form (public, non-abstract); otherwise the
		// methods are omitted (see canConvertAbstractEnumImplementsToRust).
		let emit_methods: bool = !rust_methods.isEmpty() && rust_methods.stream().allMatch(|m| m.java.is_public() && m.java.get_body().isPresent());
		let has_args: bool = info.constantArgs.stream().anyMatch(|args| !args.isEmpty());
		let impl_entries: List = ArrayList::new();
		if has_args {
			for i in 0..item.fields.size() {
				impl_entries.add(&crate::java2rust::rust_render::RustRender::accessor(item, info, &item.fields.get(i), i));
			}
		}
		if emit_methods {
			for m in rust_methods {
				impl_entries.add(&m.to_string());
			}
		}
		// Trailing comma on the last constant when the Java declaration had a
		// `;` and the Rust output represents everything after it (an impl
		// block follows) or nothing does (no methods to omit).
		let last_comma: bool = info.semicolon && (emit_methods || (has_args && !item.fields.isEmpty()) || rust_methods.isEmpty());
		sb.append(" {\n");
		for i in 0..info.constants.size() {
			sb.append('\t');
			sb.append(&info.constants.get(i));
			if i < info.constants.size() - 1 || last_comma {
				sb.append(',');
			}
			sb.append('\n');
		}
		sb.append('}');
		let r#impl: StringJoiner = StringJoiner::new("\n\n", "\n\nimpl " + item.name + " {\n", "\n}");
		r#impl.setEmptyValue("");
		for entry in impl_entries {
			r#impl.add("\t" + RustItem::reindent(entry));
		}
		sb.append(r#impl);
		return sb.toString();
	}

	fn render_record(item: &crate::java2rust::rust_item::RustItem) -> java::lang::String {
		let info: TypeInfo = item.info;
		let sb: StringBuilder = StringBuilder::new();
		// No comment on records (parity with the old RustRecord rendering).
		sb.append("#[derive(Debug, Hash, Eq, PartialEq)]\n");
		sb.append(item.visibility);
		sb.append("struct ");
		sb.append(item.name);
		sb.append(info.typarams);
		// interface impl blocks, so the header closes here and the render continues.
		if item.fields.isEmpty() {
			sb.append(';');
		}else {
			sb.append(" {\n");
			for field in item.fields {
				sb.append('\t');
				sb.append(field);
				sb.append(",\n");
			}
			sb.append('}');
		}
		let r#impl: StringJoiner = StringJoiner::new("\n\n", &"\n\nimpl%s %s {\n".formatted(info.typarams, item.name), "\n}");
		r#impl.setEmptyValue("");
		let globals: List = ArrayList::new();
		for field in item.statics {
			// D-CONST: only a `const` may be declared inside `impl`.
			if field.isConst {
				r#impl.add("\t" + RustItem::reindent(&field.to_string()));
			}else {globals.add(&field.to_string());
			}
		}
		for method in item.methods {
			r#impl.add("\t" + RustItem::reindent(&method.toString()));
		}
		sb.append(r#impl);
		sb.append(&crate::java2rust::rust_render::RustRender::render_impls(info));
		for global in globals {
			sb.append("\n\n").append(global);
		}
		return sb.toString();
	}

	/// /// D-T12-2: an anonymous class expression flattened to a top-level
	/// /// `struct Anon;` plus an inherent `impl` block. The base type's hierarchy
	/// /// and interfaces are not modeled (no traits or impl-for blocks).
	fn render_anon(item: &crate::java2rust::rust_item::RustItem) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new("struct ").append(item.name).append(";\n");
		if item.methods.isEmpty() {
			return sb.toString();
		}
		let r#impl: StringJoiner = StringJoiner::new("\n\n", &"\nimpl %s {\n".formatted(item.name), "\n}");
		for method in item.methods {
			r#impl.add("\t" + RustItem::reindent(&method.toString()));
		}
		sb.append(r#impl);
		return sb.toString();
	}

	/// /// Shared by interface items and the pre-rendered own-trait of classes
	/// /// (which renders bodyless, without the class comment).
	fn render_trait(name: &java::lang::String, visibility: &crate::java2rust::rust_visibility::RustVisibility, supertraits: &java::util::List, type_params: &java::util::List, fields: &java::util::List, methods: &java::util::List, comment: &javaparser_core::com::github::javaparser::ast::comments::comment::Comment, class_trait: bool) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		// Class traits do not repeat the class comment.
		if !class_trait {
			sb.append(&crate::java2rust::rust_render::RustRender::comment_prefix(comment));
		}
		sb.append(visibility);
		sb.append("trait ");
		sb.append(name);
		if !supertraits.isEmpty() {
			sb.append(": ").append(&String::join(", ", supertraits));
		}
		let params: StringJoiner = StringJoiner::new(", ", "<", ">");
		params.setEmptyValue("");
		for param in type_params {
			params.add(param);
		}
		sb.append(params);
		// D5: empty traits get braces (`trait X;` is a Rust parse error).
		if fields.isEmpty() && methods.isEmpty() {
			sb.append(" {}");
			return sb.toString();
		}
		sb.append(" {\n");
		for field in fields {
			sb.append('\t');
			sb.append(field);
			sb.append(",\n");
		}
		let mut first: bool = true;
		for method in methods {
			// class traits (their entries render bodyless).
			if !first && !class_trait {
				sb.append('\n');
			}
			first = false;
			let rendered: String = if java::lang::instance_of::<MethodInfo>(method) { (if class_trait { rm.to_class_trait_method() } else { rm.to_trait_method() }) } else { method.toString() };
			sb.append('\t');
			sb.append(&rendered.replace("\n", "\n\t"));
			sb.append('\n');
		}
		sb.append('}');
		return sb.toString();
	}

	fn comment_prefix(comment: &javaparser_core::com::github::javaparser::ast::comments::comment::Comment) -> java::lang::String {
		let rendered: String = Java2Rust::render_comment(comment)?;
		return if rendered.isEmpty() { "" } else { rendered + "\n" };
	}

	/// /// The pre-rendered `impl … for … {}` blocks + problems, `""` when there
	/// /// are none; the caller-appended prefix is folded in here.
	fn render_impls(info: &crate::java2rust::type_info::TypeInfo) -> java::lang::String {
		if info.impls.isEmpty() && info.implProblems.isEmpty() {
			return "";
		}
		let traits: StringJoiner = StringJoiner::new("\n\n");
		for r#trait in info.impls {
			traits.add(r#trait);
		}
		let problems: StringJoiner = StringJoiner::new("\n", "/* ", " */");
		problems.setEmptyValue("");
		for problem in info.implProblems {
			problems.add(problem);
		}
		return "\n\n" + traits + problems;
	}

	/// /// WS7: constructor fields move out of the enum body into a match-based
	/// /// accessor (`pub fn code(self) -> i32 { match self { … } }`).
	fn accessor(item: &crate::java2rust::rust_item::RustItem, info: &crate::java2rust::type_info::TypeInfo, field: &crate::java2rust::field_info::FieldInfo, index: i32) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append("pub fn ").append(field.name).append("(self) -> ").append(if field.rustType != null { field.rustType } else { "/* Java */" }).append(" {\n");
		sb.append("\tmatch self {\n");
		for i in 0..info.constants.size() {
			let args: List = info.argValues.get(i);
			let value: String = if index < args.size() { args.get(index) } else { "()" };
			sb.append("\t\t").append(item.name).append("::").append(&info.constants.get(i)).append(" => ").append(value).append(",\n");
		}
		sb.append("\t}\n}");
		return sb.toString();
	}
}