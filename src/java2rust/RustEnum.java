package java2rust;

import com.github.javaparser.ast.NodeList;
import com.github.javaparser.ast.body.EnumDeclaration;
import com.github.javaparser.ast.expr.Expression;
import com.github.javaparser.ast.type.Type;
import com.github.javaparser.resolution.declarations.ResolvedEnumDeclaration;
import org.jspecify.annotations.Nullable;

import java.util.ArrayList;
import java.util.List;
import java.util.StringJoiner;

public class RustEnum extends RustItem {
	public final EnumDeclaration java;
	public final ResolvedEnumDeclaration resolved;
	public final List<RustField> fields = new ArrayList<>();
	public final List<String> constants = new ArrayList<>();
	/// Per-constant constructor args, aligned with `constants`.
	public final List<List<Expression>> constantArgs = new ArrayList<>();
	/// True when the Java declaration separates the constants from the members
	/// with a `;` (the AST drops it; recovered from the source in DeclVisitor).
	public final boolean semicolon;
	private final List<List<String>> argValues = new ArrayList<>();

	RustEnum(EnumDeclaration java, RustPackage module, boolean semicolon) {
		super(java.getNameAsString(), module, RustVisibility.pub(java.isPublic()));
		this.java = java;
		this.resolved = java.resolve();
		this.semicolon = semicolon;
	}

	@Override
	public void analyze(JavaTranspiler transpiler) {
		super.analyze(transpiler);
		for (RustField field : fields)
			field.analyze(transpiler, this);
		for (List<Expression> args : constantArgs) {
			List<String> rendered = new ArrayList<>();
			for (Expression arg : args)
				rendered.add(transpiler.describe(arg));
			argValues.add(rendered);
		}
	}

	@Override
	public String id() {
		return resolved.getId();
	}

	public String path() {
		return "%s::%s".formatted(module.path, name);
	}

	/// Creates and returns a new field.
	public RustField field(String name, Type type, @Nullable Expression initializer) {
		RustField field = new RustField(name, type, initializer);
		fields.add(field);
		return field;
	}

	/// Registers an enum constant (unit variant) with its constructor args.
	public void constant(String name, NodeList<Expression> args) {
		constants.add(Java2Rust.toPascalCase(name));
		constantArgs.add(args);
	}

	private String commentPrefix() {
		String comment = Java2Rust.renderComment(java.getComment().orElse(null));
		return comment.isEmpty() ? "" : comment + "\n";
	}

	/// WS7: constructor fields move out of the enum body into a match-based
	/// accessor (`pub fn code(self) -> i32 { match self { … } }`).
	private String accessor(RustField field, int index) {
		StringBuilder sb = new StringBuilder();
		sb.append("pub fn ").append(field.name).append("(self) -> ")
			.append(field.rustType != null ? field.rustType : "/* Java */").append(" {\n");
		sb.append("\tmatch self {\n");
		for (int i = 0; i < constants.size(); i++) {
			List<String> args = argValues.get(i);
			String value = index < args.size() ? args.get(index) : "()";
			sb.append("\t\t").append(name).append("::").append(constants.get(i))
				.append(" => ").append(value).append(",\n");
		}
		sb.append("\t}\n}");
		return sb.toString();
	}

	@Override
	public String toString() {
		StringBuilder sb = new StringBuilder();
		sb.append(commentPrefix());
		sb.append(visibility);
		sb.append("enum ");
		sb.append(name);

		if (constants.isEmpty()) {
			sb.append(';');
			return sb.toString();
		}

		List<RustMethod> rustMethods = new ArrayList<>();
		for (IRustFunction method : methods)
			if (method instanceof RustMethod m)
				rustMethods.add(m);
		// WS7: the impl block holds the enum's methods only when every one of
		// them has a valid Rust form (public, non-abstract); otherwise the
		// methods are omitted (see canConvertAbstractEnumImplementsToRust).
		boolean emitMethods = !rustMethods.isEmpty()
			&& rustMethods.stream().allMatch(m -> m.java.isPublic() && m.java.getBody().isPresent());
		boolean hasArgs = constantArgs.stream().anyMatch(args -> !args.isEmpty());

		List<String> implEntries = new ArrayList<>();
		if (hasArgs) {
			for (int i = 0; i < fields.size(); i++)
				implEntries.add(accessor(fields.get(i), i));
		}
		if (emitMethods)
			for (RustMethod m : rustMethods)
				implEntries.add(m.toString());

		// Trailing comma on the last constant when the Java declaration had a
		// `;` and the Rust output represents everything after it (an impl
		// block follows) or nothing does (no methods to omit).
		boolean lastComma = semicolon
			&& (emitMethods || (hasArgs && !fields.isEmpty()) || rustMethods.isEmpty());

		sb.append(" {\n");
		for (int i = 0; i < constants.size(); i++) {
			sb.append('\t');
			sb.append(constants.get(i));
			if (i < constants.size() - 1 || lastComma)
				sb.append(',');
			sb.append('\n');
		}
		sb.append('}');

		StringJoiner impl = new StringJoiner("\n\n", "\n\nimpl " + name + " {\n", "\n}");
		impl.setEmptyValue("");
		for (String entry : implEntries)
			impl.add("\t" + reindent(entry));
		sb.append(impl);

		return sb.toString();
	}
}
