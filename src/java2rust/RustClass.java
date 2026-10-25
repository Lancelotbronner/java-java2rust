package java2rust;

import com.github.javaparser.ast.body.ClassOrInterfaceDeclaration;
import com.github.javaparser.ast.expr.Expression;
import com.github.javaparser.ast.type.Type;
import com.github.javaparser.resolution.declarations.ResolvedClassDeclaration;
import org.jspecify.annotations.Nullable;

import java.util.ArrayList;
import java.util.List;
import java.util.StringJoiner;

public class RustClass extends RustItem {
	public final ClassOrInterfaceDeclaration java;
	public final ResolvedClassDeclaration resolved;
	public final List<RustField> fields = new ArrayList<>();
	public final RustImpls impls;
	public final RustTyParams typarams = new RustTyParams();

	RustClass(
		String name,
		RustPackage module,
		ClassOrInterfaceDeclaration java,
		ResolvedClassDeclaration resolved,
		RustVisibility visibility
	) {
		super(name, module, visibility);
		this.java = java;
		this.resolved = resolved;
		impls = new RustImpls(this, typarams);
		resolved.getSuperClass().ifPresent(superClass -> {
			if (!superClass.getQualifiedName().equals("java.lang.Object"))
				fields.add(new RustField("base", superClass));
		});
	}

	@Override
	public void analyze(JavaTranspiler transpiler) {
		super.analyze(transpiler);
		for (RustField field : fields)
			field.analyze(transpiler, this);
		typarams.analyze(resolved, transpiler);
		impls.analyze(resolved, transpiler);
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

	private String commentPrefix() {
		String comment = Java2Rust.renderComment(java.getComment().orElse(null));
		return comment.isEmpty() ? "" : comment + "\n";
	}

	@Override
	public String toString() {
		StringBuilder sb = new StringBuilder();
		sb.append(commentPrefix());
		sb.append(visibility);
		sb.append("struct ");
		sb.append(name);
		sb.append(typarams);

		if (fields.isEmpty())
			sb.append(';');
		else {
			sb.append(" {\n");
			for (RustField field : fields) {
				sb.append('\t');
				sb.append(field);
				sb.append(",\n");
			}
			sb.append('}');
		}

		StringJoiner impl = new StringJoiner(
			"\n\n",
			"\n\nimpl%s %s {\n".formatted(typarams, name),
			"\n}");
		impl.setEmptyValue("");
		for (RustStatic field : statics)
			impl.add("\t" + reindent(field.toString()));
		for (IRustFunction method : methods)
			impl.add("\t" + reindent(method.toString()));
		sb.append(impl);

		if (!impls.isEmpty()) {
			sb.append("\n\n");
			sb.append(impls);
		}

		return sb.toString();
	}

	/// Indents every line of a method/static body one level, keeping blank
	/// lines bare (a blanket `\n` → `\n\t` replace left a stray tab on them).
	private static String reindent(String s) {
		final String[] lines = s.split("\n", -1);
		final StringBuilder sb = new StringBuilder();
		for (int i = 0; i < lines.length; i++) {
			if (i > 0)
				sb.append(lines[i].isEmpty() ? "\n" : "\n\t");
			sb.append(lines[i]);
		}
		return sb.toString();
	}
}
