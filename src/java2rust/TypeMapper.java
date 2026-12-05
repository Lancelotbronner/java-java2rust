package java2rust;

import com.github.javaparser.ast.type.ClassOrInterfaceType;
import com.github.javaparser.ast.type.Type;
import com.github.javaparser.resolution.declarations.ResolvedInterfaceDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedReferenceTypeDeclaration;
import com.github.javaparser.resolution.types.ResolvedReferenceType;
import com.github.javaparser.resolution.types.ResolvedType;
import org.jspecify.annotations.NonNull;
import org.jspecify.annotations.Nullable;

/// Maps Java types to their printed Rust names: the primitive table, lookup through the
/// {@link NameRegistry}, and — per D-JDK — paths into the assumed `java` crate for JDK
/// types (the JDK itself is never transpiled).
public record TypeMapper(NameRegistry registry, Diagnostics diagnostics) {
	public String describe(Type type) {
		if (type.isVoidType())
			return "()";
		RustPackage module = RustData.unitModule(type);
		try {
			ResolvedType ty = type.resolve();
			if (ty != null && type.isClassOrInterfaceType() && ty.isReferenceType())
				return typeName(ty.asReferenceType(), type.asClassOrInterfaceType(), module);
			if (ty != null)
				return describe(ty, module);
		} catch (RuntimeException | StackOverflowError e) {
			diagnostics.error(
				"Couldn't describe type '%s': %s".formatted(
					type,
					Diagnostics.reason(e)), type);
		}
		// javaparser's own resolution text — one sentence per type, sometimes a whole node
		// dump — has no home in a Rust signature: the report above carries it, the program
		// keeps the marker every other unknown type prints.
		return "/* Java */ %s".formatted(type);
	}

	public String describe(@NonNull ResolvedType ty) {
		return describe(ty, null);
	}

	public String describe(@NonNull ResolvedType ty, @Nullable RustPackage module) {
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
			return "&[%s]".formatted(describe(ty.asArrayType().getComponentType(), module));
		if (ty.isReferenceType())
			return typeName(ty.asReferenceType(), module);
		if (ty.isTypeVariable())
			return ty.asTypeVariable().describe();
		throw new UnsupportedOperationException("Unknown ResolvedType " + ty);
	}

	public String typeName(@NonNull ResolvedReferenceType ref) {
		return typeName(ref, null);
	}

	/// Uses a simple Rust name only when this source unit's package or imports make the Java type
	/// visible; otherwise retains its registered or D-JDK path.
	public String typeName(@NonNull ResolvedReferenceType ref, @Nullable RustPackage module) {
		ResolvedReferenceTypeDeclaration declaration = ref.getTypeDeclaration().orElse(null);
		String id = ref.getId();
		String qualifiedName = ref.getQualifiedName();
		String packageName = declaration == null ? packageName(qualifiedName) : declaration.getPackageName();
		String simpleName = declaration == null ? simpleName(qualifiedName) : declaration.getName();
		return typeName(id, qualifiedName, packageName, simpleName, module);
	}

	/// A type written without a scope is already visible under Java's package/import rules; a
	/// scoped type is shortened only when this source unit's package or imports make it visible.
	public String typeName(
		@NonNull ResolvedReferenceType ref,
		@NonNull ClassOrInterfaceType source,
		@Nullable RustPackage module
	) {
		ResolvedReferenceTypeDeclaration declaration = ref.getTypeDeclaration().orElse(null);
		String packageName = declaration == null ? packageName(ref.getQualifiedName()) : declaration.getPackageName();
		boolean imported = module != null && module.importsType(
			ref.getId(),
			ref.getQualifiedName(),
			packageName);
		if (source.getScope().isEmpty() || imported)
			return Java2Rust.escapeKeyword(source.getNameAsString());
		return typeName(ref, module);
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
				ResolvedReferenceTypeDeclaration decl = ty.asReferenceType()
					.getTypeDeclaration()
					.orElse(null);
				if (decl instanceof ResolvedInterfaceDeclaration iface) {
					// Abstract = declared, not static, not default.
					long abstracts = iface.getDeclaredMethods()
						.stream()
						.filter(m -> !m.isStatic() && !m.isDefaultMethod())
						.count();
					return abstracts == 1;
				}
			}
		} catch (RuntimeException | StackOverflowError t) {
			diagnostics.error(
				"Cannot tell whether this type has a single abstract method: %s".formatted(
					Diagnostics.reason(t)), type);
		}
		return false;
	}

	/// Returns true if a reference type should be printed with a leading `&`
	/// in a method parameter. Primitives are passed by value; every reference type —
	/// JDK classes included — is passed by reference.
	public boolean needsRef(@NonNull ResolvedType ty) {
		return ty.isReferenceType();
	}

	public String describe(@NonNull ResolvedReferenceTypeDeclaration ty) {
		return describe(ty, null);
	}

	public String describe(@NonNull ResolvedReferenceTypeDeclaration ty, @Nullable RustPackage module) {
		String id = ty.getId();
		return typeName(id, ty.getQualifiedName(), ty.getPackageName(), ty.getName(), module);
	}

	private String typeName(
		String id,
		String qualifiedName,
		String packageName,
		String simpleName,
		@Nullable RustPackage module
	) {
		if (module != null && module.importsType(id, qualifiedName, packageName))
			return Java2Rust.escapeKeyword(simpleName);
		if (registry.nameOf(id) instanceof String name)
			return name;
		if (isJdk(id))
			// D-JDK: the JDK is not transpiled, a `java` crate mirroring it is assumed, so a
			// JDK binary name already is the path into that crate (java.util.Map.Entry ->
			// java::util::Map::Entry).
			return id.replace(".", "::");
		diagnostics.error("Unknown identifier (not related to type solving) '%s'".formatted(id));
		// D-MSG: the model's one unknown-type marker, using a guessed path in the same Rust
		// syntax as the D-JDK branch above.
		return "/* Java */ %s".formatted(id.replace(".", "::"));
	}

	private static String packageName(String qualifiedName) {
		int lastDot = qualifiedName.lastIndexOf('.');
		return lastDot < 0 ? "" : qualifiedName.substring(0, lastDot);
	}

	private static String simpleName(String qualifiedName) {
		int lastDot = qualifiedName.lastIndexOf('.');
		return qualifiedName.substring(lastDot + 1);
	}

	/// D-JDK: whether a binary name belongs to the JDK (the assumed `java` crate) rather than
	/// to the sources being transpiled.
	public boolean isJdk(@NonNull String id) {
		return id.startsWith("java.") || id.startsWith("javax.");
	}
}
