package java2rust;

import com.github.javaparser.ast.ImportDeclaration;
import com.github.javaparser.ast.body.AnnotationDeclaration;
import com.github.javaparser.ast.body.ClassOrInterfaceDeclaration;
import com.github.javaparser.ast.body.EnumDeclaration;
import com.github.javaparser.ast.body.RecordDeclaration;
import com.github.javaparser.ast.comments.Comment;
import com.github.javaparser.resolution.declarations.ResolvedAnnotationDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedClassDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedInterfaceDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedRecordDeclaration;
import org.apache.commons.lang3.StringUtils;
import org.jspecify.annotations.NonNull;
import org.jspecify.annotations.Nullable;

import java.nio.file.Path;
import java.util.*;
import java.util.stream.Stream;

public final class RustPackage extends RustItem {
	public final String id;
	public final RustPath path;
	/// D-PATH: the module path rooted at this crate’s name — how a type in
	/// this module is spelled from another crate (cf. {@link RustImport}).
	public final RustPath absolute;
	public final RustJar crate;
	private final List<RustImport> imports = new ArrayList<>();
	private final List<RustPackage> subpackages = new ArrayList<>();
	private final List<RustItem> items = new ArrayList<>();
	private String packageComment;
	private @Nullable String javaPackage;
	private boolean javaLangUsed;

	RustPackage(String name, RustPackage module, RustVisibility visibility, RustJar crate) {
		super(name, module, visibility, null, null, null);
		this.crate = crate;
		List<String> trunk = ancestorsWithoutTop().map(RustPackage::use).toList().reversed();
		id = StringUtils.join(trunk, ".");
		// D-PATH: a printed module path is crate-rooted: `ancestors()` keeps the crate
		// package, whose {@link RustPackage#use} is `crate` (see {@link NameRegistry.nameOf}).
		// A module name may collide with a Rust keyword (`type` is a legal Java
		// identifier): the printed segments are escaped as `r#type` — `id` and the file on
		// disk keep the bare name, since `mod r#type;` reads `type.rs`. The `crate` root
		// is a path qualifier, not an identifier, so it never escapes.
		List<String> rooted = ancestors().map(RustPackage::use).toList().reversed();
		path = RustPath.rooted(rooted);
		List<String> printed = rooted.stream()
			.map(s -> s.equals("crate") ? s : Java2Rust.escapeKeyword(s))
			.toList();
		List<String> foreign = printed.subList(1, printed.size());
		String root = Java2Rust.escapeKeyword(crate.name);
		absolute = RustPath.rooted(foreign.isEmpty() ? List.of(root) : prepend(root, foreign));
	}

	/// Returns a stream that iterates through parent modules starting at the current module.
	public Stream<RustPackage> ancestorsWithoutTop() {
		return Stream.iterate(this, Objects::nonNull, RustPackage::moduleIfNotTop);
	}

	public String use() {
		if (module == null)
			return "crate";
		else
			return name;
	}

	/// Returns a stream that iterates through parent modules starting at the current module.
	public Stream<RustPackage> ancestors() {
		return Stream.iterate(this, Objects::nonNull, m -> m.module);
	}

	private RustPackage moduleIfNotTop() {
		if (module == null)
			return null;
		return module.module == null ? null : module;
	}

	private static List<String> prepend(String head, List<String> tail) {
		List<String> values = new ArrayList<>(tail.size() + 1);
		values.add(head);
		values.addAll(tail);
		return values;
	}

	public boolean isEmpty() {
		return items.isEmpty() && subpackages.isEmpty();
	}

	/// Stores the package-level comment(s): `direct` is attached to the
	/// PackageDeclaration, `unit` to the CompilationUnit (a javadoc directly
	/// above `package` ends up there). The javadoc renders as inner doc
	/// comments (`///!`) first, then any direct non-javadoc comment.
	public void setPackageComment(Comment direct, Comment unit) {
		Comment javadoc = null;
		if (direct != null && direct.isJavadocComment()) {
			javadoc = direct;
		} else if (unit != null && unit.isJavadocComment()) {
			javadoc = unit;
		} else if (direct != null) {
			Comment nested = direct.getComment().orElse(null);
			if (nested != null && nested.isJavadocComment())
				javadoc = nested;
		}
		String inner = Java2Rust.renderInnerComment(javadoc);
		String comment = direct != null && !direct.isJavadocComment() ? Java2Rust.renderComment(
			direct) : "";
		StringBuilder sb = new StringBuilder();
		if (!inner.isEmpty())
			sb.append(inner);
		if (!comment.isEmpty()) {
			if (!sb.isEmpty())
				sb.append('\n');
			sb.append(comment);
		}
		if (!sb.isEmpty())
			packageComment = sb.toString();
	}

	public void setJavaPackage(String javaPackage) {
		this.javaPackage = javaPackage;
	}

	/// Whether this source unit's package and imports make a Java type available by its simple name.
	public boolean importsType(String id, String qualifiedName, String packageName) {
		if ("java.lang".equals(packageName)) {
			javaLangUsed = true;
			return true;
		}
		if (Objects.equals(javaPackage, packageName))
			return true;
		for (RustImport imp : imports)
			if (imp.importsType(id, qualifiedName, packageName))
				return true;
		return false;
	}

	public @Nullable RustPackage locate(@NonNull String path) {
		if (path.equals(this.id))
			return this;
		for (RustPackage sub : subpackages) {
			RustPackage pkg = sub.locate(path);
			if (pkg != null)
				return pkg;
		}
		return null;
	}

	public void delete() {
		module.subpackages.remove(this);
	}

	public @Nullable RustPackage parent() {
		return module;
	}

	public @NonNull List<RustPackage> submodules() {
		return subpackages;
	}

	public @NonNull List<RustItem> items() {
		return items;
	}

	public String qualifiedName() {
		return StringUtils.join(ancestors().skip(1).map(RustPackage::use).toList().reversed(), ".");
	}

	/// Creates and returns a directory new submodule.
	public RustPackage submodule(String name, RustVisibility visibility) {
		String module = Java2Rust.moduleName(name);
		Optional<RustPackage> existing = subpackages.stream()
			.filter(m -> Objects.equals(m.name, module))
			.findFirst();
		if (existing.isPresent())
			return existing.get();
		RustPackage mod = new RustPackage(module, this, visibility, crate);
		subpackages.add(mod);
		return mod;
	}

	/// Creates and returns a local module.
	public RustPackage mod(String name, RustVisibility visibility) {
		RustPackage mod = new RustPackage(Java2Rust.moduleName(name), this, visibility, crate);
		items.add(mod);
		return mod;
	}

	/// Declares and returns a new class.
	public RustItem clazz(
		String name,
		ClassOrInterfaceDeclaration java,
		ResolvedClassDeclaration decl,
		RustVisibility visibility
	) {
		//TODO: Ensure struct name is PascalCase
		RustItem item = new RustItem(name, this, visibility, java, null, decl);
		items.add(item);
		return item;
	}

	//	public <T extends RustItem> item(T item) {
	//		items.add(item);
	//		return item;
	//	}

	/// Declares and returns a new record.
	public RustItem record(
		String name,
		RecordDeclaration java,
		ResolvedRecordDeclaration decl,
		RustVisibility visibility
	) {
		//TODO: Ensure struct name is PascalCase
		RustItem item = new RustItem(name, this, visibility, java, null, decl);
		items.add(item);
		return item;
	}

	/// Declares and returns a new trait.
	public RustItem trait(
		String name,
		ClassOrInterfaceDeclaration java,
		ResolvedInterfaceDeclaration decl,
		RustVisibility visibility
	) {
		//TODO: Ensure trait name is PascalCase
		RustItem item = new RustItem(name, this, visibility, java, null, decl);
		items.add(item);
		return item;
	}

	/// Declares and returns a new trait for an annotation type declaration (`@interface X`): an
	/// annotation is a type, and its members read as a trait's required methods.
	public RustItem annotation(
		String name,
		AnnotationDeclaration java,
		ResolvedAnnotationDeclaration decl,
		RustVisibility visibility
	) {
		//TODO: Ensure trait name is PascalCase
		RustItem item = new RustItem(name, this, visibility, java, null, decl);
		items.add(item);
		return item;
	}

	/// Declares and returns a new enum.
	public RustItem enumeration(EnumDeclaration java, boolean semicolon) {
		//TODO: Ensure trait name is PascalCase
		RustItem item = new RustItem(
			java.getNameAsString(),
			this,
			RustVisibility.pub(java.isPublic()),
			java,
			null,
			java.resolve());
		item.info.semicolon = semicolon;
		items.add(item);
		return item;
	}

	/// Declares and returns a new use.
	public RustImport use(
		ImportDeclaration java
	) {
		RustImport item = new RustImport(java, this);
		imports.add(item);
		return item;
	}

	public void analyzeMembers(JavaTranspiler transpiler) {
		super.analyzeMembers(transpiler);
		for (RustItem item : items)
			item.analyzeMembers(transpiler);
		// Imports only locate their module, so they belong to phase 1.
		for (RustImport imp : imports)
			imp.analyze(transpiler);
		for (RustPackage mod : subpackages)
			mod.analyzeMembers(transpiler);
	}

	public void analyzeTypes(JavaTranspiler transpiler) {
		super.analyzeTypes(transpiler);
		for (RustItem item : items)
			item.analyzeTypes(transpiler);
		for (RustPackage mod : subpackages)
			mod.analyzeTypes(transpiler);
	}

	@Override
	public String id() {
		return path.toString();
	}

	@Override
	public String path() {
		return path.toString();
	}

	@Override
	public String toString() {
		StringBuilder sb = new StringBuilder();

		if (packageComment != null)
			sb.append(packageComment).append("\n\n");

		if (!subpackages.isEmpty()) {
			for (RustPackage submodule : subpackages)
				sb.append("%smod %s;\n".formatted(
					submodule.visibility,
					Java2Rust.escapeKeyword(submodule.name)));
		}

		List<String> uses = new ArrayList<>();
		if (javaPackage != null && !javaPackage.isBlank()) {
			List<String> segments = new ArrayList<>();
			segments.add("crate");
			segments.addAll(List.of(Java2Rust.packageId(javaPackage).split("\\.")));
			uses.add("use %s::*;".formatted(RustPath.rooted(segments)));
		}
		if (javaLangUsed)
			uses.add("use java::lang::*;");
		for (RustImport imp : imports)
			uses.add(imp.toString(crate));
		if (!uses.isEmpty()) {
			for (String use : new LinkedHashSet<>(uses))
				sb.append("%s\n".formatted(use));
			sb.append("\n");
		}

		if (!items.isEmpty()) {
			StringJoiner items = new StringJoiner("\n\n");
			for (RustItem item : this.items)
				items.add(item.toString());
			sb.append(items);
		}

		return sb.toString();
	}

	private boolean usesDefaultFieldValues() {
		if (fields.stream().anyMatch(FieldInfo::hasDefault))
			return true;
		for (RustItem item : items) {
			if (item.fields.stream().anyMatch(FieldInfo::hasDefault))
				return true;
			if (item instanceof RustPackage pkg && pkg.usesDefaultFieldValues())
				return true;
		}
		return subpackages.stream().anyMatch(RustPackage::usesDefaultFieldValues);
	}

	void generate(Bundle bundle, Path parent) {
		Path dir;
		Path file;

		if (module == null) {
			dir = parent;
			file = parent.resolve("lib.rs");
		} else if (subpackages.isEmpty()) {
			dir = parent;
			file = parent.resolve(name + ".rs");
		} else {
			dir = parent.resolve(name);
			file = dir.resolve("mod.rs");
		}

		String source = toString();
		if (module == null && usesDefaultFieldValues())
			source = "#![feature(default_field_values)]\n\n" + source;
		bundle.add(file, source);

		for (RustPackage mod : subpackages)
			mod.generate(bundle, dir);
	}
}
