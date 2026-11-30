package java2rust;

import com.github.javaparser.ast.body.MethodDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedMethodDeclaration;
import org.jspecify.annotations.NonNull;
import org.jspecify.annotations.Nullable;

import java.util.Collection;
import java.util.HashMap;
import java.util.Map;

/// Everything the transpiler knows across all crates: type id → Rust
/// name, type id → IR item, and qualified method signature →
/// {@link FunctionInfo} (so a single info is shared per Java method).
/// Unregistered ids print as {@code /* Java */}.
public final class NameRegistry {
	public final Diagnostics diagnostics;
	private final Map<String, String> names = new HashMap<>();
	private final Map<String, RustItem> items = new HashMap<>();
	private final Map<String, FunctionInfo> methods = new HashMap<>();
	/// The crate currently being analyzed and printed: a type from that crate is named
	/// through `crate::`, a type from another crate through that crate’s own name
	/// (D-PATH, cf. {@link RustImport}). Set by {@link JavaTranspiler}, once per crate.
	public @Nullable String printing;

	public NameRegistry(Diagnostics diagnostics) {
		this.diagnostics = diagnostics;
	}

	public void register(RustItem item) {
		names.put(item.id(), item.path());
		items.put(item.id(), item);
	}

	/// The registered IR item for a resolved type id, if any.
	public @Nullable RustItem item(String id) {
		return items.get(id);
	}

	public void registerName(String id, String name) {
		names.put(id, name);
	}

	public @Nullable String nameOf(String id) {
		String name = names.get(id);
		return name == null ? null : qualified(id, name);
	}

	/// D-PATH: a registered path that crosses crates is rooted at the declaring crate’s
	/// name instead of `crate`. Only a name that is itself a registered path qualifies:
	/// an id re-registered with a bare simple name (D1 enums, instance fields) keeps printing bare.
	/// A static member’s id is `<declaring type id>.<member>` (see {@link StaticInfo.id})
	/// and its registered name is the declaring type’s path plus the member (see
	/// {@link JavaPreanalyzer#visit(VariableDeclarator, Object)}), so the owner supplies the path
	/// whose root gets swapped.
	private @NonNull String qualified(String id, @NonNull String name) {
		RustItem item = items.get(id);
		String path = item == null ? null : item.path();
		// A member id has no item of its own: its declaring type does, and the registered
		// name carries that type’s path, so the root can be re-rooted from the owner.
		if (path == null) {
			final int dot = id.lastIndexOf('.');
			if (dot > 0) {
				RustItem owner = items.get(id.substring(0, dot));
				if (owner != null && name.startsWith(owner.path() + "::")) {
					item = owner;
					path = owner.path();
				}
			}
		}
		if (item == null || item.module == null || printing == null || item.module.crate.name.equals(
			printing) || !name.equals(path) && !name.startsWith(path + "::"))
			return name;
		return item.absolutePath() + name.substring(path.length());
	}

	public @Nullable String nameOf(String id, String defaultValue) {
		String name = names.get(id);
		return name == null ? defaultValue : qualified(id, name);
	}

	public void register(FunctionInfo method) {
		methods.put(method.id, method);
	}

	public @Nullable FunctionInfo method(@NonNull String qualifiedSignature) {
		FunctionInfo m = methods.get(qualifiedSignature);
		if (m == null)
			diagnostics.error("Unknown method (not registered) '%s'".formatted(qualifiedSignature));
		return m;
	}

	public @Nullable FunctionInfo method(@NonNull ResolvedMethodDeclaration resolved) {
		return methods.get(resolved.getQualifiedSignature());
	}

	/// Every registered method info, for passes that walk the whole call graph
	/// (see {@link JavaTranspiler.propagateSelfMut}).
	@NonNull
	public Collection<FunctionInfo> allMethods() {
		return methods.values();
	}

	/// Every registered IR item, for passes that walk the whole type graph
	/// (see {@link JavaTranspiler.composeSupers}).
	@NonNull
	public Collection<RustItem> allItems() {
		return items.values();
	}

	/// The info for a method declaration, created (and stored on the node)
	/// when the declaration was not visited by the preanalyze pass.
	public @NonNull FunctionInfo method(@NonNull MethodDeclaration decl) {
		MethodInfo method = RustData.method(decl);
		if (method == null) {
			method = new MethodInfo(null, decl, decl.resolve());
			decl.setData(RustData.METHOD, method);
			methods.put(method.id, method);
		}
		return method;
	}
}
