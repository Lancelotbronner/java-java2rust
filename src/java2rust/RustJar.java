package java2rust;

import com.github.javaparser.JavaParser;
import com.github.javaparser.ParserConfiguration;
import com.github.javaparser.utils.SourceZip;
import org.apache.commons.io.FilenameUtils;
import org.jspecify.annotations.NonNull;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

public final class RustJar {
	/// A unique identifier for this jar, either a path or registry id.
	public final String id;
	/// The name of the crate.
	public final String name;
	/// The path of the crate on the filesystem.
	public final Path path;
	/// The units in this jar.
	public final List<RustUnit> units = new ArrayList<>();
	/// The library module, if applicable.
	public final @NonNull RustPackage lib;
	/// The executable module, if applicable.
	public final @NonNull RustPackage main;
	/// Where this crate's diagnostics go (stderr + the generated `stderr.log`).
	public final Diagnostics diagnostics;
	public final ParserConfiguration parserConfiguration;

	public RustJar(String id, String name, Path path, Diagnostics diagnostics, ParserConfiguration parserConfiguration) {
		this.id = id;
		this.name = Java2Rust.camelCaseToSnakeCase(name).replace("-", "_");
		this.path = path;
		this.diagnostics = diagnostics;
		this.parserConfiguration = parserConfiguration;
		this.lib = new RustPackage(this.name, null, RustVisibility.INFERRED, this);
		this.main = new RustPackage(this.name, null, RustVisibility.INFERRED, this);
	}

	/// Parses a source jar, creating units for each source file within.
	public static RustJar sources(String id, String name, SourceZip jar, Diagnostics diagnostics, ParserConfiguration parserConfiguration)
		throws IOException {
		RustJar crate = new RustJar(id, name, jar.getZipPath(), diagnostics, parserConfiguration);
		jar.setParserConfiguration(parserConfiguration);
		jar.parse((SourceZip.Callback) (relativeZipEntryPath, result) -> {
			RustPackage pkg = crate.lib;
			for (Path trunk : relativeZipEntryPath)
				pkg = pkg.submodule(
					FilenameUtils.removeExtension(trunk.toFile().getName()),
					RustVisibility.PUB);
			RustUnit unit = new RustUnit(
				crate,
				jar.getZipPath().resolve(relativeZipEntryPath),
				pkg,
				result);
			crate.units.add(unit);
		});
		return crate;
	}

	/// Adds a new unit to this jar.
	public void add(Path path, RustPackage pkg) throws IOException {
		units.add(new RustUnit(this, pkg, path));
	}

	public void addSourceCode(Path path, RustPackage pkg, String code) {
		JavaParser parser = new JavaParser(parserConfiguration);
		RustUnit unit = new RustUnit(this, path, pkg, parser.parse(code));
		unit.source = code;
		units.add(unit);
	}

	public void preanalyze(JavaTranspiler transpiler) {
		for (RustUnit unit : units)
			unit.preanalyze(transpiler);
	}

	public void analyzeMembers(JavaTranspiler transpiler) {
		lib.analyzeMembers(transpiler);
		main.analyzeMembers(transpiler);
	}

	public void analyzeTypes(JavaTranspiler transpiler) {
		lib.analyzeTypes(transpiler);
		main.analyzeTypes(transpiler);
	}

	public CrateOutputPlan outputPlan() {
		CrateOutputPlan.Builder plan = new CrateOutputPlan.Builder();
		if (!lib.isEmpty())
			lib.collectOutputs(plan, Path.of("src"));
		if (!main.isEmpty())
			main.collectOutputs(plan, Path.of("src"));

		//TODO: version, metadata, dependencies, etc.
		plan.add(Path.of("Cargo.toml"), cargo());
		return plan.build();
	}

	public String cargo() {
		return """
			[package]
			name = "%s"
			version = "0.1.0"
			edition = "2024"
			
			[dependencies]
			""".formatted(name);
	}
}
