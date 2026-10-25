package java2rust;

import com.github.javaparser.ast.body.ClassOrInterfaceDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedInterfaceDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedTypeParameterDeclaration;

import java.util.ArrayList;
import java.util.List;
import java.util.StringJoiner;

public class RustInterface extends RustItem {
	public final ClassOrInterfaceDeclaration java;
	public final ResolvedInterfaceDeclaration decl;
	public final List<RustField> fields = new ArrayList<>();
	public final List<String> params = new ArrayList<>();

	RustInterface(
		String name,
		RustPackage module,
		ClassOrInterfaceDeclaration java,
		ResolvedInterfaceDeclaration decl,
		RustVisibility visibility
	) {
		super(name, module, visibility);
		this.java = java;
		this.decl = decl;
	}

	@Override
	public void analyze(JavaTranspiler transpiler) {
		super.analyze(transpiler);
		for (RustField field : fields)
			field.analyze(transpiler, this);

		for (ResolvedTypeParameterDeclaration param : decl.getTypeParameters()) {
			try {
				if (!param.isBounded()) {
					params.add(param.getName());
					continue;
				}
				StringBuilder sb = new StringBuilder();
				sb.append(param.getName());
				sb.append(": ");
				StringJoiner bounds = new StringJoiner("+");
				for (var bound : param.getBounds())
					bounds.add(transpiler.describe(bound.getType()));
				sb.append(bounds);
				params.add(sb.toString());
			} catch (Throwable e) {
				System.err.println(e);
				params.add("/* %s */ %s".formatted(e.getMessage(), param.getName()));
			}
		}
	}

	@Override
	public String id() {
		return decl.getId();
	}

	public String path() {
		return "%s::%s".formatted(module.path, name);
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
		sb.append("trait ");
		sb.append(name);

		StringJoiner params = new StringJoiner(", ", "<", ">");
		params.setEmptyValue("");
		for (String param : this.params)
			params.add(param);
		sb.append(params);

		if (fields.isEmpty() && methods.isEmpty()) {
			sb.append(';');
			return sb.toString();
		}
		sb.append(" {\n");
		for (RustField field : fields) {
			sb.append('\t');
			sb.append(field);
			sb.append(",\n");
		}
		boolean first = true;
		for (IRustFunction method : methods) {
			if (!first)
				sb.append('\n');
			first = false;
			// Re-indent every line (comments included) to the trait-body indent.
			String rendered = method instanceof RustMethod rm ? rm.toTraitMethod() : method.toString();
			sb.append('\t');
			sb.append(rendered.replace("\n", "\n\t"));
			sb.append('\n');
		}
		sb.append('}');
		return sb.toString();
	}
}
