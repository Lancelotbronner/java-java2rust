import org.junit.jupiter.api.Test;

public class ImportPackageTest {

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
					l: Vec = List::of("a"),
					w: /* Java */ java::io::StringWriter /**/ = StringWriter::new(),
				}""");
	}

}
