import org.junit.jupiter.api.Test;

public class ImportPackageTest {

	// TODO: the expectation drops the field initializers (E0658 field defaults; a
	// constructor is pending) and restores the type parameter the generator drops
	// (Vec -> Vec<String>). `List::of` / `StringWriter::new()` and the `java::...`
	// paths are unresolved names: the name-mapping design (see Coverage.md).
	@Test
	public void canConvertPackageAndImportsToRust() {
		Java2Rust.assertConversion(
			"""
				package com.example;
				
				import java.util.List;
				import java.io.StringWriter;
				
				public class A {
					List<String> l = List.of("a");
					StringWriter w = new StringWriter();
				}
				""", """
				use java::util::List;
				use java::io::StringWriter;
				
				pub struct A {
					l: Vec<String>,
					w: /* Java */ java::io::StringWriter /**/,
				}""");
	}

}
