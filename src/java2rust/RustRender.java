package java2rust;

import com.github.javaparser.ast.body.AnnotationDeclaration;
import com.github.javaparser.ast.body.ClassOrInterfaceDeclaration;
import com.github.javaparser.ast.body.EnumDeclaration;
import com.github.javaparser.ast.body.RecordDeclaration;
import com.github.javaparser.ast.comments.Comment;
import org.jspecify.annotations.Nullable;

import java.util.ArrayList;
import java.util.List;
import java.util.StringJoiner;

/// Renders Rust items from the analysis data attached to their Java AST
/// nodes. Reads cached data only — never calls {@code transpiler.describe}.
public final class RustRender {

	private RustRender() {}

	public static String render(RustItem item) {
		if (item.java instanceof ClassOrInterfaceDeclaration d)
			return d.isInterface() ? renderTrait(item) : renderClass(item);
		if (item.java instanceof EnumDeclaration d)
			return renderEnum(item);
		if (item.java instanceof RecordDeclaration d)
			return renderRecord(item);
		if (item.java instanceof AnnotationDeclaration d)
			// An annotation type is a trait: its members are the required methods,
			// its `@interface` header declares no supertrait and no type parameter.
			return renderTrait(item);
		if (item.anon != null)
			return renderAnon(item);
		throw new IllegalStateException("No Java node for item %s".formatted(item.name));
	}

	private static String renderTrait(RustItem item) {
		return renderTrait(
			item.name,
			item.visibility,
			item.info.supertraits,
			item.info.typeParams,
			item.fields,
			item.methods,
			item.java.getComment().orElse(null),
			false);
	}

	private static String renderClass(RustItem item) {
		TypeInfo info = item.info;
		StringBuilder sb = new StringBuilder();
		sb.append(commentPrefix(item.java.getComment().orElse(null)));
		if (info.ownTrait != null)
			sb.append(info.ownTrait).append("\n\n");
		sb.append(item.visibility);
		sb.append("struct ");
		sb.append(item.name);
		sb.append(info.typarams);

		if (item.fields.isEmpty())
			sb.append(';');
		else {
			sb.append(" {\n");
			for (FieldInfo field : item.fields) {
				sb.append('\t');
				sb.append(field);
				sb.append(",\n");
			}
			sb.append('}');
		}

		// Chain impl-for blocks: after the struct, before the inherent impl.
		for (String block : info.traitImpls)
			sb.append("\n\n").append(block);

		StringJoiner impl = new StringJoiner(
			"\n\n",
			"\n\nimpl%s %s {\n".formatted(info.typarams, item.name),
			"\n}");
		impl.setEmptyValue("");
		// D-CONST: promoted constants belong to the impl; a `static` global does not
		// exist inside `impl` at all, so it is rendered after the item.
		List<String> globals = new ArrayList<>();
		for (StaticInfo field : item.statics)
			if (field.isConst)
				impl.add("\t" + RustItem.reindent(field.toString()));
			else
				globals.add(field.toString());
		for (FunctionInfo method : item.methods)
			// Own-trait instance methods live in the impl-for blocks.
			if (info.ownTrait == null || !(method instanceof MethodInfo m && !m.java.isStatic()))
				impl.add("\t" + RustItem.reindent(method.toString()));
		sb.append(impl);

		sb.append(renderImpls(info));

		for (String global : globals)
			sb.append("\n\n").append(global);

		return sb.toString();
	}

	private static String renderEnum(RustItem item) {
		TypeInfo info = item.info;
		StringBuilder sb = new StringBuilder();
		sb.append(commentPrefix(item.java.getComment().orElse(null)));
		sb.append(item.visibility);
		sb.append("enum ");
		sb.append(item.name);

		if (info.constants.isEmpty()) {
			sb.append(';');
			return sb.toString();
		}

		List<MethodInfo> rustMethods = new ArrayList<>();
		for (FunctionInfo method : item.methods)
			if (method instanceof MethodInfo m)
				rustMethods.add(m);
		// WS7: the impl block holds the enum's methods only when every one of
		// them has a valid Rust form (public, non-abstract); otherwise the
		// methods are omitted (see canConvertAbstractEnumImplementsToRust).
		boolean emitMethods = !rustMethods.isEmpty() && rustMethods.stream()
			.allMatch(m -> m.java.isPublic() && m.java.getBody().isPresent());
		boolean hasArgs = info.constantArgs.stream().anyMatch(args -> !args.isEmpty());

		List<String> implEntries = new ArrayList<>();
		if (hasArgs) {
			for (int i = 0; i < item.fields.size(); i++)
				implEntries.add(accessor(item, info, item.fields.get(i), i));
		}
		if (emitMethods)
			for (MethodInfo m : rustMethods)
				implEntries.add(m.toString());

		// Trailing comma on the last constant when the Java declaration had a
		// `;` and the Rust output represents everything after it (an impl
		// block follows) or nothing does (no methods to omit).
		boolean lastComma = info.semicolon && (emitMethods || (hasArgs && !item.fields.isEmpty()) || rustMethods.isEmpty());

		sb.append(" {\n");
		for (int i = 0; i < info.constants.size(); i++) {
			sb.append('\t');
			sb.append(info.constants.get(i));
			if (i < info.constants.size() - 1 || lastComma)
				sb.append(',');
			sb.append('\n');
		}
		sb.append('}');

		StringJoiner impl = new StringJoiner("\n\n", "\n\nimpl " + item.name + " {\n", "\n}");
		impl.setEmptyValue("");
		for (String entry : implEntries)
			impl.add("\t" + RustItem.reindent(entry));
		sb.append(impl);

		return sb.toString();
	}

	private static String renderRecord(RustItem item) {
		TypeInfo info = item.info;
		StringBuilder sb = new StringBuilder();

		// No comment on records (parity with the old RustRecord rendering).
		sb.append("#[derive(Debug, Hash, Eq, PartialEq)]\n");
		sb.append(item.visibility);
		sb.append("struct ");
		sb.append(item.name);
		sb.append(info.typarams);

		// Only the field list is optional: a record without instance fields still has methods, statics and
		// interface impl blocks, so the header closes here and the render continues.
		if (item.fields.isEmpty())
			sb.append(';');
		else {
			sb.append(" {\n");
			for (FieldInfo field : item.fields) {
				sb.append('\t');
				sb.append(field);
				sb.append(",\n");
			}
			sb.append('}');
		}

		StringJoiner impl = new StringJoiner(
			"\n\n",
			"\n\nimpl%s %s {\n".formatted(info.typarams, item.name),
			"\n}");
		impl.setEmptyValue("");
		List<String> globals = new ArrayList<>();
		for (StaticInfo field : item.statics)
			// D-CONST: only a `const` may be declared inside `impl`.
			if (field.isConst)
				impl.add("\t" + RustItem.reindent(field.toString()));
			else
				globals.add(field.toString());
		for (FunctionInfo method : item.methods)
			impl.add("\t" + RustItem.reindent(method.toString()));
		sb.append(impl);

		sb.append(renderImpls(info));

		for (String global : globals)
			sb.append("\n\n").append(global);

		return sb.toString();
	}

	/// D-T12-2: an anonymous class expression flattened to a top-level
	/// `struct Anon;` plus an inherent `impl` block. The base type's hierarchy
	/// and interfaces are not modeled (no traits or impl-for blocks).
	private static String renderAnon(RustItem item) {
		StringBuilder sb = new StringBuilder("struct ").append(item.name).append(";\n");
		if (item.methods.isEmpty())
			return sb.toString();
		StringJoiner impl = new StringJoiner("\n\n", "\nimpl %s {\n".formatted(item.name), "\n}");
		for (FunctionInfo method : item.methods)
			impl.add("\t" + RustItem.reindent(method.toString()));
		sb.append(impl);
		return sb.toString();
	}

	/// Shared by interface items and the pre-rendered own-trait of classes
	/// (which renders bodyless, without the class comment).
	static String renderTrait(
		String name,
		RustVisibility visibility,
		List<String> supertraits,
		List<String> typeParams,
		List<FieldInfo> fields,
		List<? extends FunctionInfo> methods,
		@Nullable Comment comment,
		boolean classTrait
	) {
		StringBuilder sb = new StringBuilder();
		// Class traits do not repeat the class comment.
		if (!classTrait)
			sb.append(commentPrefix(comment));
		sb.append(visibility);
		sb.append("trait ");
		sb.append(name);
		if (!supertraits.isEmpty())
			sb.append(": ").append(String.join(", ", supertraits));

		StringJoiner params = new StringJoiner(", ", "<", ">");
		params.setEmptyValue("");
		for (String param : typeParams)
			params.add(param);
		sb.append(params);

		// D5: empty traits get braces (`trait X;` is a Rust parse error).
		if (fields.isEmpty() && methods.isEmpty()) {
			sb.append(" {}");
			return sb.toString();
		}
		sb.append(" {\n");
		for (FieldInfo field : fields) {
			sb.append('\t');
			sb.append(field);
			sb.append(",\n");
		}
		boolean first = true;
		for (FunctionInfo method : methods) {
			// Blank line between methods: always for interfaces, never for
			// class traits (their entries render bodyless).
			if (!first && !classTrait)
				sb.append('\n');
			first = false;
			String rendered = method instanceof MethodInfo rm ? (classTrait ? rm.toClassTraitMethod() : rm.toTraitMethod()) : method.toString();
			sb.append('\t');
			sb.append(rendered.replace("\n", "\n\t"));
			sb.append('\n');
		}
		sb.append('}');
		return sb.toString();
	}

	static String commentPrefix(@Nullable Comment comment) {
		String rendered = Java2Rust.renderComment(comment);
		return rendered.isEmpty() ? "" : rendered + "\n";
	}

	/// The pre-rendered `impl … for … {}` blocks + problems, `""` when there
	/// are none; the caller-appended prefix is folded in here.
	private static String renderImpls(TypeInfo info) {
		if (info.impls.isEmpty() && info.implProblems.isEmpty())
			return "";
		StringJoiner traits = new StringJoiner("\n\n");
		for (String trait : info.impls)
			traits.add(trait);
		StringJoiner problems = new StringJoiner("\n", "/* ", " */");
		problems.setEmptyValue("");
		for (String problem : info.implProblems)
			problems.add(problem);
		return "\n\n" + traits + problems;
	}

	/// WS7: constructor fields move out of the enum body into a match-based
	/// accessor (`pub fn code(self) -> i32 { match self { … } }`).
	private static String accessor(RustItem item, TypeInfo info, FieldInfo field, int index) {
		StringBuilder sb = new StringBuilder();
		sb.append("pub fn ")
			.append(field.name)
			.append("(self) -> ")
			.append(field.rustType != null ? field.rustType : "/* Java */")
			.append(" {\n");
		sb.append("\tmatch self {\n");
		for (int i = 0; i < info.constants.size(); i++) {
			List<String> args = info.argValues.get(i);
			String value = index < args.size() ? args.get(index) : "()";
			sb.append("\t\t")
				.append(item.name)
				.append("::")
				.append(info.constants.get(i))
				.append(" => ")
				.append(value)
				.append(",\n");
		}
		sb.append("\t}\n}");
		return sb.toString();
	}
}
