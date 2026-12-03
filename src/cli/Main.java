package cli;

import com.github.javaparser.ParseResult;
import com.github.javaparser.ParserConfiguration;
import com.github.javaparser.Problem;
import com.github.javaparser.StaticJavaParser;
import com.github.javaparser.ast.CompilationUnit;
import java2rust.JavaTranspiler;
import java2rust.RustJar;
import picocli.CommandLine;
import picocli.CommandLine.Option;
import picocli.CommandLine.Parameters;

import java.io.File;
import java.io.IOException;
import java.nio.file.Paths;
import java.util.Arrays;

@CommandLine.Command(name = "java2rust", version = "java2rust 1.0", mixinStandardHelpOptions = true)
public class Main implements Runnable {
	@Option(names = "--language")
	private ParserConfiguration.LanguageLevel languageLevel = ParserConfiguration.LanguageLevel.JAVA_25;

	public static void main(String[] args) {
		int exitCode = new CommandLine(new Main()).execute(args);
		System.exit(exitCode);
	}

	@CommandLine.Command(name = "transpile", description = "Transpiles a Java project into Rust crates.")
	void transpile(
		@Parameters(paramLabel = "<output>", description = "The directory in which to generate Rust crates.", index = "0") File output,
		@Option(names = "--sources", description = "Java files or directories to convert to Rust crates.") File[] sources,
		@Option(names = "--maven") String[] maven
	) {
		if (output == null)
			throw new CommandLine.ParameterException(
				new CommandLine(this),
				"Missing required parameter: <output>");

		ParserConfiguration config = new ParserConfiguration();
		config.setLanguageLevel(languageLevel);
		StaticJavaParser.setConfiguration(config);

		JavaTranspiler transpiler = new JavaTranspiler();
		config.setSymbolResolver(transpiler.solver);

		File[] sourceFiles = sources == null ? new File[0] : sources;
		String[] dependencies = maven == null ? new String[0] : maven;

		for (int i = 0; i < sourceFiles.length; i++) {
			try {
				sourceFiles[i] = sourceFiles[i].getCanonicalFile();
			} catch (IOException e) {
				transpiler.diagnostics.errorEveryTime("Failed to resolve sources: %s".formatted(e));
			}
		}

		boolean hasError = false;
		for (String dep : dependencies) {
			System.out.println("=> " + dep);
			try {
				transpiler.addMavenDependency(dep);
			} catch (Exception e) {
				transpiler.diagnostics.errorEveryTime(e.toString());
				hasError = true;
			}
		}
		if (hasError)
			return;

		for (File source : sourceFiles) {
			System.out.printf("=> %s\n", source);
			transpiler.addSourceDirectory(source);
		}

		System.out.printf("==> Processing %s crates...\n", transpiler.crates.size());
		transpiler.preanalyze();

		System.out.printf("==> Analyzing %s crates...\n", transpiler.numberOfTasksToAnalyze());
		transpiler.analyze();

		System.out.printf("==> Generating %s crates...\n", transpiler.crates.size());
		for (RustJar jar : transpiler.crates)
			System.out.printf("\t%s\n", jar.name);
		try {
			transpiler.generate(output.toPath());
		} catch (IOException e) {
			transpiler.diagnostics.errorEveryTime("\tFailed to write: %s".formatted(e.getLocalizedMessage()));
		}

		System.out.println("==> Done!");
	}

	@CommandLine.Command(name = "tests", description = "[developer tool] Validates that unit tests have valid Java and Rust.")
	void tests(
		@Parameters(arity = "1..*", paramLabel = "<input>", description = "The files or directories containing the unit tests to validate.", index = "0") File[] inputs
	) {
		TestParser parser = new TestParser(languageLevel);
		Arrays.stream(inputs).forEach(parser::process);

		int passed = 0, failed = 0;
		for (TestParser.Test test : parser.tests) {
			System.out.printf("=== %s ===%n", test.where().describe());

			// Validate the input Java: parse it and report any problems.
			ParseResult<CompilationUnit> javaResult = parser.parse(test.java().text());
			if (!javaResult.isSuccessful()) {
				System.err.printf(
					"%s: invalid Java snippet at line %d, column %d (problem positions are snippet-relative)%n",
					test.where().file(),
					test.java().line(),
					test.java().column());
				for (Problem p : javaResult.getProblems())
					System.err.printf("%s%n", p);
			}

			// rustfmt will report invalid syntax, this is critical to ensure our tests expect valid Rust.
			String expected = rustfmt(test.rust().text(), test);

			if (expected == null || !javaResult.isSuccessful()) {
				System.out.printf(
					"--- Java at %s line %d, column %d ---%n",
					test.where().file(),
					test.java().line(),
					test.java().column());
				System.out.println(test.java().text());
				System.out.printf(
					"--- Rust at %s line %d, column %d ---%n",
					test.where().file(),
					test.rust().line(),
					test.rust().column());
				System.out.println(test.rust().text());
				failed++;
				continue;
			}

			passed++;
		}
		System.out.printf("%n%d valid, %d invalid%n", passed, failed);
	}

	/// Runs `input` through rustfmt, returning the formatted output or null on failure.
	private String rustfmt(String input, TestParser.Test test) {
		String rustfmtPath = Paths.get(System.getProperty("user.home"), ".cargo", "bin", "rustfmt")
			.toString();
		try {
			Process process = new ProcessBuilder(
				rustfmtPath,
				"+nightly",
				"--edition",
				"2024",
				"--emit",
				"stdout").start();
			process.outputWriter().write(input);
			process.outputWriter().close();
			String output = process.inputReader().readAllAsString();
			int exit = process.waitFor();
			if (exit != 0) {
				String err = process.errorReader().readAllAsString();
				System.err.printf("%s", err);
				return null;
			}
			return output;
		} catch (IOException | InterruptedException e) {
			if (e instanceof InterruptedException)
				Thread.currentThread().interrupt();
			System.err.printf(
				"RUSTFMT %s (Rust snippet at line %d, column %d; positions are snippet-relative): %s%n",
				test.where().describe(),
				test.rust().line(),
				test.rust().column(),
				e);
			return null;
		}
	}

	@Override
	public void run() {

	}
}
