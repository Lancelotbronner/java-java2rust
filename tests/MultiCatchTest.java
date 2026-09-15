import org.junit.jupiter.api.Test;

public class MultiCatchTest {

	@Test
	public void canConvertMultiCatchWithFinallyToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					void m() {
						try {
							throw new IllegalStateException();
						} catch (IllegalArgumentException | IllegalStateException e) {
							System.out.println(e);
						} catch (Exception e) {
							System.out.println(e);
						} finally {
							System.out.println("end");
						}
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self) /* thrown(java.lang.IllegalStateException) */ {
						let r0 = 'try0: {
							break 'try0 Err(IllegalStateException::new());
							break 'try0 Ok(());
						};
						match r0 {
							Err(e @ IllegalArgumentExceptionIllegalStateException | ) => {
								System::out.println(e);
							},
							Err(e @ Exception) => {
								System::out.println(e);
							},
							Err(e) => Err(e)?,
							Ok => (),
						}
						System::out.println("end");
					
					}
				}""");
	}

}
