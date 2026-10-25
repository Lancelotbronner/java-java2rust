package java2rust;

import com.github.javaparser.ast.body.ClassOrInterfaceDeclaration;
import com.github.javaparser.ast.type.Type;
import com.github.javaparser.resolution.declarations.ResolvedInterfaceDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedTypeParameterDeclaration;
import com.github.javaparser.resolution.types.ResolvedReferenceType;
import org.jspecify.annotations.Nullable;

import java.util.ArrayList;
import java.util.List;
import java.util.StringJoiner;

public class RustInterface extends RustItem {
	public final ClassOrInterfaceDeclaration java;
	public final @Nullable ResolvedInterfaceDeclaration decl;
	public final List<RustField> fields = new ArrayList<>();
	public final List<String> params = new ArrayList<>();
	public final List<String> supertraits = new ArrayList<>();
	/// Blank line between every pair of methods (interfaces); when false,
	/// only body-ful methods are separated by a blank line (class traits).
	private final boolean blankBetweenBodyless;

	RustInterface(
		String name,
		RustPackage module,
		ClassOrInterfaceDeclaration java,
		ResolvedInterfaceDeclaration decl,
		RustVisibility visibility
	) {
		this(name, module, java, decl, visibility, true);
	}

	RustInterface(
		String name,
		RustPackage module,
		ClassOrInterfaceDeclaration java,
		@Nullable ResolvedInterfaceDeclaration decl,
		RustVisibility visibility,
		boolean blankBetweenBodyless
	) {
		super(name, module, visibility);
		this.java = java;
		this.decl = decl;
		this.blankBetweenBodyless = blankBetweenBodyless;
	}

	@Override
	public void analyze(JavaTranspiler transpiler) {
		super.analyze(transpiler);
		for (RustField field : fields)
			field.analyze(transpiler, this);

		// Supertraits from the `extends` clause.
		for (Type t : java.getExtendedTypes()) {
			try {
				ResolvedReferenceType ref = t.resolve().asReferenceType();
				RustItem item = transpiler.item(ref.getId());
				supertraits.add(item != null ? item.implPath() : transpiler.typeName(ref));
			} catch (Throwable e) {
				System.err.println(e);
				supertraits.add("/* %s */".formatted(e.getMessage()));
			}
		}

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
		// Class traits (decl == null) do not repeat the class comment.
		if (decl != null)
			sb.append(commentPrefix());
		sb.append(visibility);
		sb.append("trait ");
		sb.append(name);
		if (!supertraits.isEmpty())
			sb.append(": ").append(String.join(", ", supertraits));

		StringJoiner params = new StringJoiner(", ", "<", ">");
		params.setEmptyValue("");
		for (String param : this.params)
			params.add(param);
		sb.append(params);

		// D5: empty traits get braces (`trait X;` is a Rust parse error).
		if (fields.isEmpty() && methods.isEmpty()) {
			sb.append(" {}");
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
			// Blank line between methods: always for interfaces, never for
			// class traits (their entries render bodyless).
			if (!first && blankBetweenBodyless)
				sb.append('\n');
			first = false;
			// Re-indent every line (comments included) to the trait-body indent.
			String rendered = method instanceof RustMethod rm
				? (decl == null ? rm.toClassTraitMethod() : rm.toTraitMethod())
				: method.toString();
			sb.append('\t');
			sb.append(rendered.replace("\n", "\n\t"));
			sb.append('\n');
		}
		sb.append('}');
		return sb.toString();
	}
}
