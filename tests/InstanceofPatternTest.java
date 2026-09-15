import org.junit.jupiter.api.Test;

public class InstanceofPatternTest {

	@Test
	public void canConvertInstanceofPatternToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					void m(Object o) {
						if (o instanceof String s) {
							System.out.println(s.length());
						}
						if (!(o instanceof Integer i)) {
							System.out.println("not int");
						}
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self, o: ()) {
						if o instanceof String {
							System::out.println(&s.length());
						}
						if !(o instanceof Integer) {
							System::out.println("not int");
						}
					}
				}""");
	}

}
