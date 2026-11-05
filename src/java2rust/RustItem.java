package java2rust;

import com.github.javaparser.ast.body.*;
import com.github.javaparser.ast.expr.ObjectCreationExpr;
import com.github.javaparser.resolution.declarations.ResolvedReferenceTypeDeclaration;
import org.jspecify.annotations.Nullable;

import java.util.ArrayList;
import java.util.List;

/// One Rust crate item (class, interface, enum, record, or anonymous
/// class). All computed information lives either on the item's Java AST
/// node (via {@link RustData}) or in {@link #info}; this class is the thin
/// registry entry that links the two.
public class RustItem {
	/// The Rust name of this item.
	public final String name;
	public final RustPackage module;
	public final RustVisibility visibility;
	/// The Java type declaration node; null for packages and anonymous
	/// classes.
	public final @Nullable TypeDeclaration<?> java;
	/// The creation node for anonymous classes; null for all other items.
	public final @Nullable ObjectCreationExpr anon;
	public final @Nullable ResolvedReferenceTypeDeclaration resolved;
	public final TypeInfo info = new TypeInfo();
	public final List<FunctionInfo> methods = new ArrayList<>();
	/// Instance (non-static) fields, in source order; a class that extends
	/// another registered class gets {@link BaseFieldInfo} first, holding the
	/// superclass as `base: <superclass>` instead of flattening its fields.
	public final List<FieldInfo> fields = new ArrayList<>();
	public final List<StaticInfo> statics = new ArrayList<>();

	public RustItem(
		String name,
		RustPackage module,
		RustVisibility visibility,
		@Nullable TypeDeclaration<?> java,
		@Nullable ObjectCreationExpr anon,
		@Nullable ResolvedReferenceTypeDeclaration resolved
	) {
		this.name = name;
		this.module = module;
		this.visibility = visibility;
		this.java = java;
		this.anon = anon;
		this.resolved = resolved;
	}

	/// Phase 1: this item’s statics, methods and fields.
	public void analyzeMembers(JavaTranspiler transpiler) {
		for (StaticInfo field : statics)
			field.analyze(transpiler);
		for (FunctionInfo method : methods)
			method.analyze(transpiler);
		// Anonymous classes never analyzed their fields (D-T12-2 parity).
		if (anon == null)
			for (FieldInfo field : fields)
				field.analyze(transpiler);
	}

	/// Phase 2: the type-level analysis, which renders signature data phase 1
	/// produced - an `impl <super> for <sub>` block re-prints another
	/// item’s methods, so that item must be through phase 1 first (see
	/// {@link JavaTranspiler.analyze}, which orders the phases crate-wide).
	public void analyzeTypes(JavaTranspiler transpiler) {
		info.analyze(this, transpiler);
	}

	public @Nullable String id() {
		if (resolved != null)
			return resolved.getId();
		if (anon != null)
			return "anon::" + name;
		return null;
	}

	public String path() {
		return "%s::%s".formatted(module.path, name);
	}

	/// D-PATH: this item’s path as it must be written from another crate: rooted at
	/// the crate’s name instead of the `crate` root (see
	/// {@link NameRegistry.nameOf}, which picks between {@link #path()} and this).
	public String absolutePath() {
		return "%s::%s".formatted(module.absolute, name);
	}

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
			java.setData(RustData.FIELD, field);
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
			declarator.setData(RustData.STATIC, info);
			statics.add(info);
		}
		return info;
	}

	public MethodInfo method(MethodDeclaration java) {
		MethodInfo method = RustData.method(java);
		if (method == null) {
			method = new MethodInfo(this, java, java.resolve());
			java.setData(RustData.METHOD, method);
			methods.add(method);
		}
		return method;
	}

	public ConstructorInfo constructor(ConstructorDeclaration java) {
		ConstructorInfo method = RustData.constructor(java);
		if (method == null) {
			method = new ConstructorInfo(this, java, java.resolve());
			java.setData(RustData.CONSTRUCTOR, method);
			methods.add(method);
		}
		return method;
	}

	public InitInfo initializer(InitializerDeclaration java) {
		InitInfo method = RustData.initializer(java);
		if (method == null) {
			method = new InitInfo(this, java);
			java.setData(RustData.INITIALIZER, method);
			methods.add(method);
		}
		return method;
	}

	/// Comments out every line of rendered output, keeping blank lines bare
	/// ({@link InitInfo} renders an initializer block only to comment it out — see
	/// {@link InitInfo.render}).
	public static String commented(String s) {
		final String[] lines = s.split("\n", -1);
		final StringBuilder sb = new StringBuilder();
		for (int i = 0; i < lines.length; i++) {
			if (i > 0)
					sb.append('\n');
			sb.append(lines[i].isEmpty() ? "//" : "// " + lines[i]);
		}
		return sb.toString();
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

	@Override
	public String toString() {
		return RustRender.render(this);
	}
}
