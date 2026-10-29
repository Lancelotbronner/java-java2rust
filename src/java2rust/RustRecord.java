package java2rust;

import com.github.javaparser.resolution.declarations.ResolvedRecordDeclaration;

import java.util.List;
import java.util.StringJoiner;

public class RustRecord extends RustItem {
	public final ResolvedRecordDeclaration decl;
	public final RustImpls impls;
	public final RustTyParams typarams = new RustTyParams();

	RustRecord(
		String name,
		RustPackage module,
		ResolvedRecordDeclaration decl,
		RustVisibility visibility
	) {
		super(name, module, visibility);
		this.decl = decl;
		this.impls = new RustImpls(this, typarams);
	}

	@Override
	public void analyze(JavaTranspiler transpiler) {
		super.analyze(transpiler);
		for (FieldInfo field : fields)
			field.analyze(transpiler);
		typarams.analyze(decl, transpiler);
		impls.analyze(decl, transpiler);
	}

	@Override
	public String id() {
		return decl.getId();
	}

	public String path() {
		return "%s::%s".formatted(module.path, name);
	}

	@Override
	public String toString() {
		StringBuilder sb = new StringBuilder();

		sb.append("#[derive(Debug, Hash, Eq, PartialEq)]\n");
		sb.append(visibility);
		sb.append("struct ");
		sb.append(name);
		sb.append(typarams);

		if (fields.isEmpty()) {
			sb.append(';');
			return sb.toString();
		}

		sb.append(" {\n");
		for (FieldInfo field : fields) {
			sb.append('\t');
			sb.append(field);
			sb.append(",\n");
		}
		sb.append('}');

		StringJoiner impl = new StringJoiner(
			"\n\n",
			"\n\nimpl%s %s {\n".formatted(typarams, name),
			"}");
		impl.setEmptyValue("");
		for (StaticInfo field : statics)
			impl.add("\t" + field.toString().replace("\n", "\n\t"));
		for (FunctionInfo method : methods)
			impl.add(method.toString());
		sb.append(impl);

		if (!impls.isEmpty()) {
			sb.append("\n\n");
			sb.append(impls);
		}

		return sb.toString();
	}
}

