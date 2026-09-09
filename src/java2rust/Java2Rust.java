package java2rust;

import com.github.javaparser.ParserConfiguration;
import com.github.javaparser.StaticJavaParser;
import com.github.javaparser.ast.comments.BlockComment;
import com.github.javaparser.ast.comments.Comment;
import com.github.javaparser.ast.comments.JavadocComment;
import com.github.javaparser.ast.comments.LineComment;
import org.apache.commons.lang3.ArrayUtils;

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