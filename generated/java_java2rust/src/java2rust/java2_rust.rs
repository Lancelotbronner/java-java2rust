use javaparser_core::com::github::javaparser::parser_configuration::ParserConfiguration;
use javaparser_core::com::github::javaparser::static_java_parser::StaticJavaParser;
use javaparser_core::com::github::javaparser::ast::comments::block_comment::BlockComment;
use javaparser_core::com::github::javaparser::ast::comments::comment::Comment;
use javaparser_core::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment;
use javaparser_core::com::github::javaparser::ast::comments::line_comment::LineComment;
use commons_lang3::org::apache::commons::lang3::array_utils::ArrayUtils;
use java::util::Set;
use java::util::StringJoiner;

pub struct Java2Rust;

impl Java2Rust {
	/*
		public static String convert(CompilationUnit unit, RustModule mod) {
			IdTrackerVisitor idTrackerVisitor = new IdTrackerVisitor();
			IdTracker idTracker = new IdTracker();
			idTrackerVisitor.visit(unit, idTracker);
			TypeTrackerVisitor typeTrackerVisitor = new TypeTrackerVisitor(idTracker);
			typeTrackerVisitor.visit(unit, null);

			RustVisitor dumper = new RustVisitor();
			dumper.visit(unit, null);
			return dumper.getSource();
		}
		 */
	pub fn identifier(java: &java::lang::String) -> java::lang::String {
		if Character::isLowerCase(&java.charAt(0)) {
			let sb: StringBuilder = StringBuilder::new();
			for c in java.toCharArray() {
				if Character::isUpperCase(c) {
					sb.append("_").append(&Character::toLowerCase(c));
				} else {
					sb.append(c);
				}
			}
			return sb.toString();
		}
		return java;
	}

	pub fn pascal_case_to_snake_case(java: &java::lang::String) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		let chars: [Character; _] = ArrayUtils::to_object(&java.toCharArray());
		let mut i: i32 = 0;
		for c in chars {
			if Character::isUpperCase(c) {
				if !sb.isEmpty() && !Character::isUpperCase(&ArrayUtils::get(chars, i + 1, '\0')) {
					sb.append('_');
				}
				sb.append(&Character::toLowerCase(c));
			} else {
				sb.append(c);
			}
			i += 1;
		}
		return sb.toString();
	}

	pub fn camel_case_to_snake_case(java: &java::lang::String) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		let chars: [Character; _] = ArrayUtils::to_object(&java.toCharArray());
		let mut i: i32 = 0;
		for c in chars {
			if Character::isUpperCase(c) {
				// trailing capital: getX -> getx).
				if i > 0 {
					sb.append('_');
				}
				sb.append(&Character::toLowerCase(c));
			} else {
				sb.append(c);
			}
			i += 1;
		}
		return sb.toString();
	}

	/// /// Normalizes a Java package or source-file name into a valid Rust module
	/// /// identifier: snake_case, then every character that cannot appear in a Rust
	/// /// identifier (`package-info.java` -> `package_info`) becomes an underscore,
	/// /// and a leading digit is prefixed. Keyword collisions are handled by
	/// /// {@link escapeKeyword} at the print sites, because the module's file on disk
	/// /// keeps the unescaped name (`mod r#type;` reads `type.rs`).
	pub fn module_name(java: &java::lang::String) -> java::lang::String {
		let name: String = crate::java2rust::java2_rust::Java2Rust::camel_case_to_snake_case(java);
		let sb: StringBuilder = StringBuilder::new();
		for c in name.toCharArray() {
			sb.append(if Character::isLetterOrDigit(c) || c == '_' { c } else { '_' });
		}
		if sb.isEmpty() || Character::isDigit(&sb.charAt(0)) {
			sb.insert(0, '_');
		}
		return sb.toString();
	}

	/// /// A Java package path in the module spelling of the tree a run writes: every segment goes
	/// /// through {@link moduleName}, because that is how the package's directory is named — which is
	/// /// what {@link RustPackage#id} joins with dots and {@link JavaTranspiler#locate} matches against.
	/// /// Keyword collisions stay unescaped, as in `id` (`mod r#type;` reads `type.rs`).
	pub fn package_id(java_path: &java::lang::String) -> java::lang::String {
		let segments: StringJoiner = StringJoiner::new(".");
		for segment in java_path.split("\\.") {
			segments.add(&crate::java2rust::java2_rust::Java2Rust::module_name(segment));
		}
		return segments.toString();
	}

	/// /// identifier marker (`type` -> `r#type`); other names are returned unchanged.
	pub fn escape_keyword(name: &java::lang::String) -> java::lang::String {
		if crate::java2rust::java2_rust::RUST_KEYWORDS.contains(name) {
			return "r#" + name;
		}
		return name;
	}

	pub fn to_pascal_case(java: &java::lang::String) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		let mut capitalize_next: bool = true;
		for c in java.toCharArray() {
			if c == '_' {
				capitalize_next = true;
			} else if capitalize_next {
				sb.append(&Character::toUpperCase(c));
				capitalize_next = false;
			} else {
				sb.append(&Character::toLowerCase(c));
			}
		}
		return sb.toString();
	}

	/// /// Renders a JavaParser comment as a Rust comment string.
	pub fn render_comment(c: &javaparser_core::com::github::javaparser::ast::comments::comment::Comment) -> java::lang::String {
		if c == null {
			return "";
		}
		if c.is_javadoc_comment() {
			let jc: JavadocComment = c.as_javadoc_comment()?;
			let content: String = jc.get_content();
			let sb: StringBuilder = StringBuilder::new();
			for line in content.split("\n") {
				let mut trimmed: String = line.trim();
				if trimmed.startsWith("*") {
					trimmed = trimmed.substring(1).trim();
				}
				if trimmed.isEmpty() {
					continue;
				}
				if !sb.isEmpty() {
					sb.append("\n");
				}
				sb.append("/// ").append(trimmed);
			}
			return sb.toString();
		} else if c.is_line_comment() {
			return "//" + c.as_line_comment()?.get_content();
		} else if c.is_block_comment() {
			return "/*" + c.as_block_comment()?.get_content() + "*/";
		}
		return "";
	}

	/// /// Renders a package-level javadoc as a Rust inner doc comment (`///!`).
	pub fn render_inner_comment(c: &javaparser_core::com::github::javaparser::ast::comments::comment::Comment) -> java::lang::String {
		if c == null {
			return "";
		}
		if c.is_javadoc_comment() {
			let jc: JavadocComment = c.as_javadoc_comment()?;
			let content: String = jc.get_content();
			let sb: StringBuilder = StringBuilder::new();
			for line in content.split("\n") {
				let mut trimmed: String = line.trim();
				if trimmed.startsWith("*") {
					trimmed = trimmed.substring(1).trim();
				}
				if trimmed.isEmpty() {
					continue;
				}
				if !sb.isEmpty() {
					sb.append("\n");
				}
				sb.append("///! ").append(trimmed);
			}
			return sb.toString();
		}
		return crate::java2rust::java2_rust::Java2Rust::render_comment(c)?;
	}
}

static RUST_KEYWORDS: java::util::Set = Set::of("as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "abstract", "become", "box", "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try");