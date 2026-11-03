import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.nio.file.Files;
import java.nio.file.Path;

import com.github.javaparser.ParserConfiguration;
import com.github.javaparser.StaticJavaParser;
import java2rust.JavaTranspiler;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.assertTrue;

public class DiagnosticsTest {

	// Every diagnostic printed to stderr while running the pipeline must also be
	// persisted in an `stderr.log` written next to the generated crates.
	@Test
	public void diagnosticsArePersistedWithGeneratedSources() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("diag_src");
		Files.createDirectories(source.resolve("src/a"));
		Files.writeString(
			source.resolve("src/a/A.java"),
			"package a;\npublic class A { UnknownType f; }\n");
		Path output = source.resolve("out");

		JavaTranspiler transpiler = new JavaTranspiler();
		ParserConfiguration config = new ParserConfiguration();
		config.setLanguageLevel(ParserConfiguration.LanguageLevel.JAVA_25);
		config.setSymbolResolver(transpiler.solver);
		StaticJavaParser.setConfiguration(config);
		ByteArrayOutputStream printed = new ByteArrayOutputStream();
		PrintStream original = System.err;
		try {
			System.setErr(new PrintStream(printed));
			transpiler.addSourceDirectory(source.toFile());
			transpiler.preanalyze();
			transpiler.analyze();
			transpiler.generate(output);
		} finally {
			System.setErr(original);
		}

		Path log = output.resolve("stderr.log");
		assertTrue(Files.exists(log), "expected stderr.log next to the generated crates");
		String persisted = Files.readString(log);
		assertTrue(
			persisted.contains("Couldn't describe type: "),
			"expected the unresolvable field type in " + log);
		for (String line : printed.toString().split("\n"))
			if (!line.isBlank())
				assertTrue(
					persisted.contains(line),
					"stderr output not persisted in stderr.log: " + line);
	}

}
