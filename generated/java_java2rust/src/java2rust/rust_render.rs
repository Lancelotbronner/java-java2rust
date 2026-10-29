use javaparser_core::com::github::javaparser::ast::body::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::body::EnumDeclaration;
use javaparser_core::com::github::javaparser::ast::body::RecordDeclaration;
use javaparser_core::com::github::javaparser::ast::comments::Comment;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::util::ArrayList;
use java::util::List;
use java::util::StringJoiner;

/// /// Renders Rust items from the analysis data attached to their Java AST
/// /// nodes. Reads cached data only — never calls {@code transpiler.describe}.
pub struct RustRender;

impl RustRender {
	pub fn render(item: &java2rust::rust_item::RustItem) -> String {
		if item.java instanceof ClassOrInterfaceDeclaration {
			return if d.is_interface() { java2rust::rust_render::RustRender::render_trait(item) } else { java2rust::rust_render::RustRender::render_class(item) };
		}
		if item.java instanceof EnumDeclaration {
			return java2rust::rust_render::RustRender::render_enum(item);
		}
		if item.java instanceof RecordDeclaration {
			return java2rust::rust_render::RustRender::render_record(item);
		}
		if item.anon != null {
			return java2rust::rust_render::RustRender::render_anon(item);
		}
		return Err(IllegalStateException::new(&"No Java node for item %s".formatted(item.name)));
	}

	fn render_class(item: &java2rust::rust_item::RustItem) -> String {
		let info: TypeInfo = item.info;
		let sb: StringBuilder = StringBuilder::new();
		sb.append(&java2rust::rust_render::RustRender::comment_prefix(&item.java.get_comment().orElse(null)));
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
		let impl_: StringJoiner = StringJoiner::new("\n\n", &"\n\nimpl%s %s {\n".formatted(info.typarams, item.name), "\n}");
		impl_.setEmptyValue("");
		for field in item.statics {
			impl_.add(format!("\t{a0 = RustItem::reindent(&field.to_string())}"));
		}
		for method in item.methods {
			// Own-trait instance methods live in the impl-for blocks.
			if info.ownTrait == null || !(method instanceof MethodInfo && !m.java.is_static()) {
				impl_.add(format!("\t{a0 = RustItem::reindent(&method.toString())}"));
			}
		}
		sb.append(impl_);
		sb.append(&java2rust::rust_render::RustRender::render_impls(info));
		return sb.toString();
	}

	/// /// The pre-rendered `impl … for … {}` blocks + problems, `""` when there
	/// /// are none; the caller-appended prefix is folded in here.
	fn render_impls(info: &java2rust::type_info::TypeInfo) -> String {
		if info.impls.isEmpty() && info.implProblems.isEmpty() {
			return "";
		}
		let traits: StringJoiner = StringJoiner::new("\n\n");
		for trait_ in info.impls {
			traits.add(trait_);
		}
		let problems: StringJoiner = StringJoiner::new("\n", "/* ", " */");
		problems.setEmptyValue("");
		for problem in info.implProblems {
			problems.add(problem);
		}
		return format!("\n\n{traits}{problems}");
	}

	fn render_trait(item: &java2rust::rust_item::RustItem) -> String {
		return java2rust::rust_render::RustRender::render_trait(item.name, item.visibility, item.info.supertraits, item.info.typeParams, item.fields, item.methods, &item.java.get_comment().orElse(null), false);
	}

	/// /// Shared by interface items and the pre-rendered own-trait of classes
	/// /// (which renders bodyless, without the class comment).
	fn render_trait(name: String, visibility: &/* Java */ java2rust::RustVisibility /**/, supertraits: Vec<String>, type_params: Vec<String>, fields: Vec<java2rust::field_info::FieldInfo>, methods: Vec<java2rust::function_info::FunctionInfo>, comment: &com::github::javaparser::ast::comments::comment::Comment, class_trait: bool) -> String {
		let sb: StringBuilder = StringBuilder::new();
		// Class traits do not repeat the class comment.
		if !class_trait {
			sb.append(&java2rust::rust_render::RustRender::comment_prefix(comment));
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
			let rendered: String = if method instanceof MethodInfo { (if class_trait { rm.to_class_trait_method() } else { rm.to_trait_method() }) } else { method.toString() };
			sb.append('\t');
			sb.append(&rendered.replace("\n", "\n\t"));
			sb.append('\n');
		}
		sb.append('}');
		return sb.toString();
	}

	fn render_enum(item: &java2rust::rust_item::RustItem) -> String {
		let info: TypeInfo = item.info;
		let sb: StringBuilder = StringBuilder::new();
		sb.append(&java2rust::rust_render::RustRender::comment_prefix(&item.java.get_comment().orElse(null)));
		sb.append(item.visibility);
		sb.append("enum ");
		sb.append(item.name);
		if info.constants.isEmpty() {
			sb.append(';');
			return sb.toString();
		}
		let rust_methods: Vec<MethodInfo> = ArrayList::new();
		for method in item.methods {
			if method instanceof MethodInfo {
				rust_methods.add(m);
			}
		}
		// WS7: the impl block holds the enum's methods only when every one of
		// them has a valid Rust form (public, non-abstract); otherwise the
		// methods are omitted (see canConvertAbstractEnumImplementsToRust).
		let emit_methods: bool = !rust_methods.isEmpty() && rust_methods.stream().allMatch(|m| m.java.is_public() && m.java.get_body().isPresent());
		let has_args: bool = info.constantArgs.stream().anyMatch(|args| !args.isEmpty());
		let impl_entries: Vec<String> = ArrayList::new();
		if has_args {
			for i in 0..item.fields.size() {
				impl_entries.add(&java2rust::rust_render::RustRender::accessor(item, info, &item.fields.get(i), i));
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
		let impl_: StringJoiner = StringJoiner::new("\n\n", format!("\n\nimpl {a0 = item.name} {\n"), "\n}");
		impl_.setEmptyValue("");
		for entry in impl_entries {
			impl_.add(format!("\t{a0 = RustItem::reindent(entry)}"));
		}
		sb.append(impl_);
		return sb.toString();
	}

	/// /// WS7: constructor fields move out of the enum body into a match-based
	/// /// accessor (`pub fn code(self) -> i32 { match self { … } }`).
	fn accessor(item: &java2rust::rust_item::RustItem, info: &java2rust::type_info::TypeInfo, field: &java2rust::field_info::FieldInfo, index: i32) -> String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append("pub fn ").append(field.name).append("(self) -> ").append(if field.rustType != null { field.rustType } else { "/* Java */" }).append(" {\n");
		sb.append("\tmatch self {\n");
		for i in 0..info.constants.size() {
			let args: Vec<String> = info.argValues.get(i);
			let value: String = if index < args.size() { args.get(index) } else { "()" };
			sb.append("\t\t").append(item.name).append("::").append(&info.constants.get(i)).append(" => ").append(value).append(",\n");
		}
		sb.append("\t}\n}");
		return sb.toString();
	}

	fn render_record(item: &java2rust::rust_item::RustItem) -> String {
		let info: TypeInfo = item.info;
		let sb: StringBuilder = StringBuilder::new();
		// No comment on records (parity with the old RustRecord rendering).
		sb.append("#[derive(Debug, Hash, Eq, PartialEq)]\n");
		sb.append(item.visibility);
		sb.append("struct ");
		sb.append(item.name);
		sb.append(info.typarams);
		if item.fields.isEmpty() {
			sb.append(';');
			return sb.toString();
		}
		sb.append(" {\n");
		for field in item.fields {
			sb.append('\t');
			sb.append(field);
			sb.append(",\n");
		}
		sb.append('}');
		let impl_: StringJoiner = StringJoiner::new("\n\n", &"\n\nimpl%s %s {\n".formatted(info.typarams, item.name), "}");
		impl_.setEmptyValue("");
		for field in item.statics {
			impl_.add(format!("\t{a0 = field.to_string().replace("\n", "\n\t")}"));
		}
		for method in item.methods {
			impl_.add(&method.toString());
		}
		sb.append(impl_);
		sb.append(&java2rust::rust_render::RustRender::render_impls(info));
		return sb.toString();
	}

	/// /// D-T12-2: an anonymous class expression flattened to a top-level
	/// /// `struct Anon;` plus an inherent `impl` block. The base type's hierarchy
	/// /// and interfaces are not modeled (no traits or impl-for blocks).
	fn render_anon(item: &java2rust::rust_item::RustItem) -> String {
		let sb: StringBuilder = StringBuilder::new("struct ").append(item.name).append(";\n");
		if item.methods.isEmpty() {
			return sb.toString();
		}
		let impl_: StringJoiner = StringJoiner::new("\n\n", &"\nimpl %s {\n".formatted(item.name), "\n}");
		for method in item.methods {
			impl_.add(format!("\t{a0 = RustItem::reindent(&method.toString())}"));
		}
		sb.append(impl_);
		return sb.toString();
	}

	fn comment_prefix(comment: &com::github::javaparser::ast::comments::comment::Comment) -> String {
		let rendered: String = Java2Rust::render_comment(comment)?;
		return if rendered.isEmpty() { "" } else { format!("{rendered}\n") };
	}

	fn new() -> java2rust::rust_render::RustRender {}
}