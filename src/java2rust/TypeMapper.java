package java2rust;

import com.github.javaparser.ast.type.Type;
import com.github.javaparser.resolution.declarations.ResolvedInterfaceDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedReferenceTypeDeclaration;
import com.github.javaparser.resolution.types.ResolvedReferenceType;
import com.github.javaparser.resolution.types.ResolvedType;
import com.github.javaparser.resolution.types.ResolvedWildcard;
import org.jspecify.annotations.NonNull;
import org.jspecify.annotations.Nullable;

import java.util.List;
import java.util.Map;
import java.util.function.Supplier;

/// Maps Java types to their printed Rust names: the primitive table, the
/// built-in JDK alias table, and lookup through the {@link NameRegistry}.
public final class TypeMapper {
	/// Built-in mapping from common JDK types to their Rust equivalents.
	/// Consulted in describeViaId before the /* Java */ fallback so that
	/// params and locals agree on how JDK types are rendered.
	private static final Map<String, String> JDK_TYPES = Map.ofEntries(
		Map.entry("java.lang.String", "String"),
		Map.entry("java.lang.Integer", "i32"),
		Map.entry("java.lang.Long", "i64"),
		Map.entry("java.lang.Double", "f64"),
		Map.entry("java.lang.Float", "f32"),
		Map.entry("java.lang.Boolean", "bool"),
		Map.entry("java.lang.Byte", "i8"),
		Map.entry("java.lang.Short", "i16"),
		Map.entry("java.lang.Character", "u16"),
		Map.entry("java.lang.Object", "()"),
		Map.entry("java.util.List", "Vec"),
		Map.entry("java.util.Map", "HashMap"),
		Map.entry("java.util.Set", "HashSet")
	);

	public final NameRegistry registry;
	public final Diagnostics diagnostics;

	public TypeMapper(NameRegistry registry, Diagnostics diagnostics) {
		this.registry = registry;
		this.diagnostics = diagnostics;
	}

	public String describe(Type type) {
		if (type.isVoidType())
			return "()";
		try {
			ResolvedType ty = type.resolve();
			if (ty != null)
				return describe(ty);
		} catch (Throwable e) {
			diagnostics.errorEveryTime("Couldn't describe type: %s".formatted(e.getLocalizedMessage()));
			return "/* %s */ %s".formatted(e.getMessage(), type);
		}
		return "/* Java */ %s".formatted(type);
	}

	public String describe(@NonNull ResolvedType ty) {
		if (ty.isPrimitive())
			return switch (ty.asPrimitive()) {
				case BYTE -> "i8";
				case SHORT -> "i16";
				case CHAR -> "u16";
				case INT -> "i32";
				case LONG -> "i64";
				case BOOLEAN -> "bool";
				case FLOAT -> "f32";
				case DOUBLE -> "f64";
			};
		if (ty.isArray())
			return "&[%s]".formatted(describe(ty.asArrayType().getComponentType()));
		if (ty.isReferenceType()) {
			ResolvedReferenceType ref = ty.asReferenceType();
			String id = ref.getId();
			if (registry.nameOf(id) instanceof String name)
				return name;
			// D1: JDK aliases are printed bare WITH their type arguments
			// (java.util.List<String> → Vec<String>).
			if (JDK_TYPES.get(id) instanceof String mapped)
				return withTypeArgs(mapped, ref);
			return this.describeViaId(id, ref.describe());
		}
		if (ty.isTypeVariable())
			return ty.asTypeVariable().describe();
		throw new UnsupportedOperationException("Unknown ResolvedType " + ty);
	}

	/// D1: the Rust name for a resolvable reference type — its JDK alias
	/// (`java.util.List` → `Vec`, `java.lang.Integer` → `i32`, …) or its
	/// bare simple name (`java.util.Optional` → `Optional`). Type arguments
	/// are added by the caller.
	public String typeName(@NonNull ResolvedReferenceType ref) {
		if (JDK_TYPES.get(ref.getId()) instanceof String mapped)
			return mapped;
		String qualified = ref.getQualifiedName();
		return qualified.substring(qualified.lastIndexOf('.') + 1);
	}

	/// D-T12-2: true when the target type of an anonymous class is an
	/// interface with exactly one abstract (non-static) method — the
	/// expression prints as a Rust closure.
	public boolean isSam(@Nullable Type type) {
		if (type == null)
			return false;
		try {
			ResolvedType ty = type.resolve();
			if (ty.isReferenceType()) {
				ResolvedReferenceTypeDeclaration decl = ty
					.asReferenceType()
					.getTypeDeclaration()
					.orElse(null);
				if (decl instanceof ResolvedInterfaceDeclaration iface) {
					// Abstract = declared, not static, not default.
					long abstracts = iface
						.getDeclaredMethods()
						.stream()
						.filter(m -> !m.isStatic() && !m.isDefaultMethod())
						.count();
					return abstracts == 1;
				}
			}
		} catch (Throwable t) {
			diagnostics.errorEveryTime("In isSam: %s".formatted(t.getLocalizedMessage()));
		}
		return false;
	}

	/// Returns true if a reference type should be printed with a leading `&`
	/// in a method parameter. JDK-mapped types (String, i32, Vec, …) are
	/// passed by value, so they do not need a reference; custom class
	/// reference types do.
	public boolean needsRef(@NonNull ResolvedType ty) {
		if (!ty.isReferenceType())
			return false;
		String id = ty.asReferenceType().getId();
		return !JDK_TYPES.containsKey(id);
	}

	private String withTypeArgs(String name, ResolvedReferenceType ref) {
		List<ResolvedType> args = ref.typeParametersValues();
		if (args.isEmpty())
			return name;
		StringBuilder sb = new StringBuilder(name).append('<');
		for (int i = 0; i < args.size(); i++) {
			if (i > 0)
				sb.append(", ");
			sb.append(describeTypeArg(args.get(i)));
		}
		return sb.append('>').toString();
	}

	private String describeTypeArg(ResolvedType arg) {
		if (arg.isWildcard()) {
			// D1: wildcards drop to their bound (`? extends T`, `? super T` → `T`)
			ResolvedWildcard w = arg.asWildcard();
			if (w.isBounded())
				return describe(w.getBoundedType());
			return "?";
		}
		try {
			return describe(arg);
		} catch (Throwable t) {
			return "/* Java */";
		}
	}

	public String describe(@NonNull ResolvedReferenceTypeDeclaration ty) {
		return describeViaId(ty.getId(), ty.getName());
	}

	private String describeViaId(@NonNull String id, String insert) {
		return describeViaId(id, () -> insert);
	}

	private String describeViaId(@NonNull String id, Supplier<String> insert) {
		if (registry.nameOf(id) instanceof String name)
			return name;
		if (JDK_TYPES.get(id) instanceof String mapped)
			return mapped;
		diagnostics.error("Unknown identifier (not related to type solving) '%s'".formatted(id));
		//		String name = insert.get().replace(".", "::");
		//		return names.put(id, name);
		return "/* Java */ %s /**/".formatted(id.replace(".", "::"));
	}
}
