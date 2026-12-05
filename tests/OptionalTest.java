import org.junit.jupiter.api.Test;

public class OptionalTest {

	@Test
	public void canConvertOptionalToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					void m(java.util.Optional<String> o) {
						if (o.isPresent()) System.out.println(o.get());
						if (o.isEmpty()) System.out.println("empty");
						o.ifPresent(s -> System.out.println(s));
						String s = o.orElse("d");
					}
				}
				""", """
				use java::lang::*;

				pub struct A;
				
				impl A {
					fn m(&self, o: &java::util::Optional) {
						if o.isPresent() {
							System::out.println(&o.get());
						}
						if o.isEmpty() {
							System::out.println("empty");
						}
						o.ifPresent(|s| System::out.println(s));
						let s: String = o.orElse("d");
					}
				}
				""");
	}

}
