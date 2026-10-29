package java2rust;

import com.github.javaparser.ast.body.*;

import java.util.ArrayList;
import java.util.List;

public abstract class RustItem {
	/// The Rust name of this item.
	public final String name;
	public final RustPackage module;
	public final RustVisibility visibility;
	public final List<FunctionInfo> methods = new ArrayList<>();
	/// Instance (non-static) fields, in source order; flattened superclass
	/// fields are shared {@link FieldInfo} instances (D7).
	public final List<FieldInfo> fields = new ArrayList<>();
	public final List<StaticInfo> statics = new ArrayList<>();

	protected RustItem(String name, RustPackage module, RustVisibility visibility) {
		this.name = name;
		this.module = module;
		this.visibility = visibility;
	}

	public void analyze(JavaTranspiler transpiler) {
		for (StaticInfo field : statics)
			field.analyze(transpiler);
		for (FunctionInfo method : methods)
			method.analyze(transpiler);
	}

	public abstract String id();

	public abstract String path();

	/// Path used in supertrait / `impl … for …` positions: `pub` items
	/// print their crate path, other items print bare.
	public String implPath() {
		return visibility == RustVisibility.PUB ? path() : name;
	}

	public String name() {
		return name;
	}

	/// The field info for an instance field declarator, created (and stored
	/// on the node) when the declarator is first visited.
	public FieldInfo field(VariableDeclarator java) {
		FieldInfo field = RustData.field(java);
		if (field == null) {
			field = new FieldInfo(java);
			RustData.field(java, field);
			fields.add(field);
		}
		return field;
	}

	/// The info for a static field declarator, created (and stored on the
	/// node) when the declarator is first visited.
	public StaticInfo staticField(FieldDeclaration field, VariableDeclarator declarator) {
		StaticInfo info = RustData.staticField(declarator);
		if (info == null) {
			info = new StaticInfo(field, declarator);
			RustData.staticField(declarator, info);
			statics.add(info);
		}
		return info;
	}

	public MethodInfo method(MethodDeclaration java) {
		MethodInfo method = RustData.method(java);
		if (method == null) {
			method = new MethodInfo(this, java, java.resolve());
			RustData.method(java, method);
			methods.add(method);
		}
		return method;
	}

	public ConstructorInfo constructor(ConstructorDeclaration java) {
		ConstructorInfo method = RustData.constructor(java);
		if (method == null) {
			method = new ConstructorInfo(this, java, java.resolve());
			RustData.constructor(java, method);
			methods.add(method);
		}
		return method;
	}

	public InitInfo initializer(InitializerDeclaration java) {
		InitInfo method = RustData.initializer(java);
		if (method == null) {
			method = new InitInfo(this, java);
			RustData.initializer(java, method);
			methods.add(method);
		}
		return method;
	}

	/// Indents every line of a body one level, keeping blank lines bare
	/// (a blanket `\n` → `\n\t` replace left a stray tab on them).
	public static String reindent(String s) {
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
