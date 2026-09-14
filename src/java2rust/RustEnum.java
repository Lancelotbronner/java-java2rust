package java2rust;

import com.github.javaparser.ast.body.EnumDeclaration;
import com.github.javaparser.ast.expr.Expression;
import com.github.javaparser.ast.type.Type;
import com.github.javaparser.resolution.declarations.ResolvedEnumDeclaration;
import org.jspecify.annotations.Nullable;

import java.util.ArrayList;
import java.util.List;

public class RustEnum extends RustItem {
	public final EnumDeclaration java;
	public final ResolvedEnumDeclaration resolved;

	public final List<RustField> fields = new ArrayList<>();
	public final List<String> constants = new ArrayList<>();

	RustEnum(EnumDeclaration java, RustPackage module) {
		super(java.getNameAsString(), module, RustVisibility.pub(java.isPublic()));
		this.java = java;
		this.resolved = java.resolve();
	}

	@Override
	public void analyze(JavaTranspiler transpiler) {
		super.analyze(transpiler);
		for (RustField field : fields)
			field.analyze(transpiler, this);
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

	/// Registers an enum constant as a unit variant.
	public void constant(String name) {
		constants.add(Java2Rust.toPascalCase(name));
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
		sb.append("enum ");
		sb.append(name);

		if (constants.isEmpty() && fields.isEmpty()) {
			sb.append(';');
			return sb.toString();
		}

		sb.append(" {\n");
		List<String> lines = new ArrayList<>();
		lines.addAll(constants);
		for (RustField field : fields)
			lines.add(field.toString());
		for (int i = 0; i < lines.size(); i++) {
			sb.append('\t');
			sb.append(lines.get(i));
			if (i < lines.size() - 1)
				sb.append(',');
			sb.append('\n');
		}
		sb.append('}');

		return sb.toString();
	}
}

