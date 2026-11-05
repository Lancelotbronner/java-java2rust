package java2rust;

import com.github.javaparser.ParserConfiguration;
import com.github.javaparser.StaticJavaParser;
import com.github.javaparser.ast.comments.BlockComment;
import com.github.javaparser.ast.comments.Comment;
import com.github.javaparser.ast.comments.JavadocComment;
import com.github.javaparser.ast.comments.LineComment;
import org.apache.commons.lang3.ArrayUtils;

import java.util.Set;
import java.util.StringJoiner;

public class Java2Rust {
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

	public static String identifier(String java) {
		if (Character.isLowerCase(java.charAt(0))) {
			StringBuilder sb = new StringBuilder();
			for (Character c : java.toCharArray()) {
				if (Character.isUpperCase(c)) {
					sb.append("_").append(Character.toLowerCase(c));
				} else {
					sb.append(c);
				}
			}
			return sb.toString();
		}
		return java;
	}

	public static String pascalCaseToSnakeCase(String java) {
		StringBuilder sb = new StringBuilder();
		Character[] chars = ArrayUtils.toObject(java.toCharArray());
		int i = 0;
		for (Character c : chars) {
			if (Character.isUpperCase(c)) {
				if (!sb.isEmpty() && !Character.isUpperCase(ArrayUtils.get(chars, i + 1, '\0')))
					sb.append('_');
				sb.append(Character.toLowerCase(c));
			} else {
				sb.append(c);
			}
			i++;
		}
		return sb.toString();
	}

	public static String camelCaseToSnakeCase(String java) {
		StringBuilder sb = new StringBuilder();
		Character[] chars = ArrayUtils.toObject(java.toCharArray());
		int i = 0;
		for (Character c : chars) {
			if (Character.isUpperCase(c)) {
				// Separate every non-leading capital letter, so runs of capitals split
				// per letter (xAA -> x_a_a, methodMIs -> method_m_is, getX -> get_x)
				// rather than being treated as one acronym (which also mishandled a
				// trailing capital: getX -> getx).
				if (i > 0)
					sb.append('_');
				sb.append(Character.toLowerCase(c));
			} else {
				sb.append(c);
			}
			i++;
		}
		return sb.toString();
	}

	/// Rust keywords and reserved words that must not be used as identifiers.
	private static final Set<String> RUST_KEYWORDS = Set.of(
		"as", "async", "await", "break", "const", "continue", "crate", "dyn",
		"else", "enum", "extern", "false", "fn", "for", "if", "impl", "in",
		"let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
		"self", "Self", "static", "struct", "super", "trait", "true", "type",
		"unsafe", "use", "where", "while",
		"abstract", "become", "box", "do", "final", "macro", "override",
		"priv", "typeof", "unsized", "virtual", "yield", "try");

	/// Normalizes a Java package or source-file name into a valid Rust module
	/// identifier: snake_case, then every character that cannot appear in a Rust
	/// identifier (`package-info.java` -> `package_info`) becomes an underscore,
	/// and a leading digit is prefixed. Keyword collisions are handled by
	/// {@link escapeKeyword} at the print sites, because the module's file on disk
	/// keeps the unescaped name (`mod r#type;` reads `type.rs`).
	public static String moduleName(String java) {
		String name = camelCaseToSnakeCase(java);
		StringBuilder sb = new StringBuilder();
		for (char c : name.toCharArray())
			sb.append(Character.isLetterOrDigit(c) || c == '_' ? c : '_');
		if (sb.isEmpty() || Character.isDigit(sb.charAt(0)))
			sb.insert(0, '_');
		return sb.toString();
	}

	/// A Java package path in the module spelling of the tree a run writes: every segment goes
	/// through {@link moduleName}, because that is how the package's directory is named — which is
	/// what {@link RustPackage#id} joins with dots and {@link JavaTranspiler#locate} matches against.
	/// Keyword collisions stay unescaped, as in `id` (`mod r#type;` reads `type.rs`).
	public static String packageId(String javaPath) {
		StringJoiner segments = new StringJoiner(".");
		for (String segment : javaPath.split("\\."))
			segments.add(moduleName(segment));
		return segments.toString();
	}

	/// identifier marker (`type` -> `r#type`); other names are returned unchanged.
	public static String escapeKeyword(String name) {
		if (RUST_KEYWORDS.contains(name))
			return "r#" + name;
		return name;
	}

	public static String toPascalCase(String java) {
		StringBuilder sb = new StringBuilder();
		boolean capitalizeNext = true;
		for (char c : java.toCharArray()) {
			if (c == '_') {
				capitalizeNext = true;
			} else if (capitalizeNext) {
				sb.append(Character.toUpperCase(c));
				capitalizeNext = false;
			} else {
				sb.append(Character.toLowerCase(c));
			}
		}
		return sb.toString();
	}

	/// Renders a JavaParser comment as a Rust comment string.
	public static String renderComment(Comment c) {
		if (c == null)
			return "";
		if (c.isJavadocComment()) {
			JavadocComment jc = c.asJavadocComment();
			String content = jc.getContent();
			StringBuilder sb = new StringBuilder();
			for (String line : content.split("\n")) {
				String trimmed = line.trim();
				if (trimmed.startsWith("*"))
					trimmed = trimmed.substring(1).trim();
				if (trimmed.isEmpty())
					continue;
				if (!sb.isEmpty())
					sb.append("\n");
				sb.append("/// ").append(trimmed);
			}
			return sb.toString();
		} else if (c.isLineComment()) {
			return "//" + c.asLineComment().getContent();
		} else if (c.isBlockComment()) {
			return "/*" + c.asBlockComment().getContent() + "*/";
		}
		return "";
	}

	/// Renders a package-level javadoc as a Rust inner doc comment (`///!`).
	public static String renderInnerComment(Comment c) {
		if (c == null)
			return "";
		if (c.isJavadocComment()) {
			JavadocComment jc = c.asJavadocComment();
			String content = jc.getContent();
			StringBuilder sb = new StringBuilder();
			for (String line : content.split("\n")) {
				String trimmed = line.trim();
				if (trimmed.startsWith("*"))
					trimmed = trimmed.substring(1).trim();
				if (trimmed.isEmpty())
					continue;
				if (!sb.isEmpty())
					sb.append("\n");
				sb.append("///! ").append(trimmed);
			}
			return sb.toString();
		}
		return renderComment(c);
	}
}