With a closed enum model, the **enum discriminant is the Java class id**. You still generate a `JavaClassId` enum, but it is mostly a mirror of the runtime object enum variants. The useful part is the generated subtype relationship:

```rust
A
├─ B
└─ C
```

can become:

```rust
#[derive(Clone, Copy, PartialEq)]
enum JavaClassId {
    A,
    B,
    C,
}

pub fn parent_class_id(id: JavaClassId) -> Option<JavaClassId> {
    match id {
        JavaClassId::A => None,
        JavaClassId::B => Some(JavaClassId::A),
        JavaClassId::C => Some(JavaClassId::B),
    }
}

pub fn is_subclass_of(src: JavaClassId, target: JavaClassId) -> bool {
    match src {
        target => true,
        _ => match parent_class_id(src) {
            None => false,
            Some(parent) => is_subclass_of(parent, target),
        },
    }
}
```

Then Java:

```java
obj instanceof B
```

can become:

```rust
is_subclass_of(obj.class_id(), JavaClassId::B)
```

or, if the generated view enum is small and known, simply:

```rust
match obj {
    ARef::B(_) => true,
    ARef::C(_) => true,
    ARef::A(_) => false,
}
```

But the class-id route is usually easier to generate uniformly, especially for:

- `getClass()`
- `isInstance()`
- reflection-like APIs
- downcasting from `Object`
- many non-final classes

---

## Closed enum + class id example

Assume this Java hierarchy:

```java
class A {
    public int a;
    public void m1() { System.out.println(a + " " + m2()); }
    public int m2() { return 1; }
}

class B extends A {
    public int d;
    public void m1() {
        super.m1();
        System.println(d);
    }
    public int m2() { return 2; }
}

class C extends B {
    public int e;
    public int m2() { return 3; }
}
```

A closed enum object model could look like this.

---

## 1. Generated class id enum

```rust
#[derive(Clone, Copy, PartialEq)]
pub enum JavaClassId {
    A,
    B,
    C,
}
```

Generated hierarchy functions:

```rust
pub fn parent_class_id(id: JavaClassId) -> Option<JavaClassId> {
    match id {
        JavaClassId::A => None,
        JavaClassId::B => Some(JavaClassId::A),
        JavaClassId::C => Some(JavaClassId::B),
    }
}

pub fn is_subclass_of(src: JavaClassId, target: JavaClassId) -> bool {
    match src {
        target => true,
        _ => match parent_class_id(src) {
            None => false,
            Some(parent) => is_subclass_of(parent, target),
        },
    }
}
```

You could also generate interface masks if Java interfaces are supported:

```rust
#[derive(Clone, Copy, PartialEq)]
pub enum JavaInterfaceId {
    Runnable,
    Comparable,
}

pub fn implements_interface(id: JavaClassId, iface: JavaInterfaceId) -> bool { ... }
```

For larger programs, you might generate bit masks instead of recursive functions:

```rust
#[repr(C)]
pub type JavaClassMask = u64;

pub fn class_mask(id: JavaClassId) -> JavaClassMask {
    match id {
        JavaClassId::A => 0b001,
        JavaClassId::B => 0b011,
        JavaClassId::C => 0b111,
        _ => 0,
    }
}

pub fn java_instanceof_class(obj: JavaClassId, target: JavaClassId) -> bool {
    (class_mask(obj) & (JavaClassMask(1) << class_index(target))) != 0
}
```

But the recursive version is easier to generate initially.

---

## 2. Generated concrete structs

Define the concrete field structs first, because the reference enums will mention them.

```rust
pub mod classes {
    pub struct A {
        pub a: i32,
        pub b: i32,
        pub c: i32,
    }

    pub struct B {
        pub base: A;
        pub d: i32;
    }

    pub struct C {
        pub base: B;
        pub e: i32;
    }
}
```

If you keep per-class modules, order generation so concrete class structs are defined before view enums. Otherwise Rust cannot forward-reference `B::Class` from `A::Class` or `A::Ref`.

---

## 3. Generated Java reference enum for static type `A`

For a Java variable of static type `A`, the only possible runtime classes are `A`, `B`, and `C`.

```rust
pub enum ARef {
    A(classes.A),
    B(classes.B),
    C(classes.C),
}
```

This enum is the Java `A` object reference.

---

## 4. Class id methods

```rust
impl ARef {
    pub fn class_id(self: &Self) -> JavaClassId {
        match self {
            ARef::A(_) => JavaClassId::A,
            ARef::B(_) => JavaClassId::B,
            ARef::C(_) => JavaClassId::C,
        }
    }

    pub fn is_instance_of(self: &Self, target: JavaClassId) -> bool {
        is_subclass_of(self.class_id(), target)
    }
}
```

Java:

```java
obj instanceof B
```

becomes:

```rust
obj.is_instance_of(JavaClassId::B)
```

or:

```rust
is_subclass_of(obj.class_id(), JavaClassId::B)
```

---

## 5. Base-view accessors

For Java field access and downcasts, generate accessors that return references into the nested base structs.

```rust
impl ARef {
    pub fn ref_A(self: &Self) -> &classes::A {
        match self {
            ARef::A(a) => a,
            ARef::B(b) => &b.base,
            ARef::C(c) => &c.base.base,
        }
    }

    pub fn ref_B(self: &Self) -> Option<&classes::B> {
        match self {
            ARef::A(_) => None,
            ARef::B(b) => Some(b),
            ARef::C(c) => Some(&c.base),
        }
    }

    pub fn ref_C(self: &Self) -> Option<&classes::C> {
        match self {
            ARef::A(_) => None,
            ARef::B(_) => None,
            ARef::C(c) => Some(c),
        }
    }

    pub fn mut_A(self: &mut Self) -> &classes::A {
        match self {
            ARef::A(a) => a,
            ARef::B(b) => &b.base,
            ARef::C(c) => &c.base.base,
        }
    }

    pub fn mut_B(self: &mut Self) -> Option<&classes::B> {
        match self {
            ARef::A(_) => None,
            ARef::B(b) => Some(b),
            ARef::C(c) => Some(&c.base),
        }
    }

    pub fn mut_C(self: &mut Self) -> Option<&classes::C> {
        match self {
            ARef::A(_) => None,
            ARef::B(_) => None,
            ARef::C(c) => Some(c),
        }
    }
}
```

Then Java:

```java
((B) obj).d = 42;
```

becomes something like:

```rust
obj.mut_B().expect("invariant: obj is B subtype").d = 42;
```

or, generated more carefully after an `instanceof` check:

```rust
if obj.is_instance_of(JavaClassId::B) {
    if let Some(b) = obj.mut_B() {
        b.d = 42;
    }
}
```

---

## 6. Dynamic method dispatch

For every virtual Java method callable through `A`, generate a dispatch method on `ARef` that maps each runtime variant to the most specific implementation body.

Assume these Java method signatures, simplified with generated suffixes:

```java
void m1()
int m2()
```

The generated dispatch methods look like:

```rust
impl ARef {
    // Java A.m1(), B.m1(), C inherits B.m1()
    pub fn m1(self: &Self) {
        match self {
            ARef::A(_) => self.m1_A(),
            ARef::B(_) => self.m1_B(),
            ARef::C(_) => self.m1_B(), // C inherits B's m1
        }
    }

    // Java A.m2(), B.m2(), C.m2()
    pub fn m2(self: &Self) -> i32 {
        match self {
            ARef::A(_) => self.m2_A(),
            ARef::B(_) => self.m2_B(),
            ARef::C(_) => self.m2_C(),
        }
    }
}
```

Now generate each method body with the declaring Java class suffixed into the Rust name:

```rust
impl ARef {
    // Implementation body of Java A.m1()
    pub fn m1_A(self: &Self) {
        // Java:
        // System.out.println(this.a + " " + this.m2());
        //
        // A's field access uses ref_A().
        // Virtual method calls use self.m2().
        println!("{} {}", self.ref_A().a, self.m2());
    }

    // Implementation body of Java B.m1()
    pub fn m1_B(self: &Self) {
        // Java:
        // super.m1();
        // System.out.println(this.d);
        //
        // super.m1() calls A's body, but virtual calls inside it still dispatch
        // through the full ARef object.
        self.m1_A();

        // Java field access in B's method uses B's field d.
        println!("{}", self.ref_B().expect("invariant: object is B subtype").d);
    }

    // If C overrides m1, generate this:
    pub fn m1_C(self: &Self) {
        self.m1_B(); // super.m1()
        println!("{}", self.ref_C().expect("invariant: object is C").e);
    }

    // Java A.m2()
    pub fn m2_A(self: &Self) -> i32 {
        1
    }

    // Java B.m2()
    pub fn m2_B(self: &Self) -> i32 {
        2
    }

    // Java C.m2()
    pub fn m2_C(self: &Self) -> i32 {
        3
    }
}
```

This gives correct dynamic dispatch.

Example:

```rust
let obj: ARef = ARef::C(classes::C {
    base: classes::B {
        base: classes::A {
            a: 7,
            b: 0,
            c: 0,
        },
        d: 1,
    },
    e: 5,
});

obj.m1();
```

Call flow:

```text
obj.m1()
  -> m1() sees ARef::C
  -> calls m1_B()
  -> m1_B() calls m1_A()
  -> m1_A() calls self.m2()
  -> self.m2() sees ARef::C
  -> calls m2_C()
```

That matches Java:

```java
A obj = new C();
obj.m1();
```

where:

- `A.m1()` calls virtual `m2()`
- `C` overrides `m2()`

even if `C` inherits `B.m1()`.

---

## 7. Downcasting using class id plus base views

Java:

```java
A obj = new C();

if (obj instanceof B) {
    B b = (B) obj;
    System.out.println(b.d);
}
```

Generated:

```rust
let obj: ARef = ARef::C(...);

if obj.is_instance_of(JavaClassId::B) {
    if let Some(b) = obj.ref_B() {
        println!("{}", b.d);
    }
}
```

If you want to avoid the extra `Option` because Java has already checked `instanceof`, generate the generated code as:

```rust
if obj.is_instance_of(JavaClassId::B) {
    let b: classes::B = *obj.ref_B().unwrap();
    println!("{}", b.d);
}
```

Better still, generate a helper:

```rust
pub fn downcast_to_B(obj: &ARef) -> Option<&classes::B> {
    match obj {
        ARef::A(_) => None,
        ARef::B(b) => Some(b),
        ARef::C(c) => Some(&c.base),
    }
}
```

Then:

```rust
if let Some(b) = downcast_to_B(obj) {
    println!("{}", b.d);
}
```

Java `instanceof` can be generated as:

```rust
downcast_to_B(obj).is_some()
```

or more cheaply using class id:

```rust
is_subclass_of(obj.class_id(), JavaClassId::B)
```

For downcasts to final leaf classes, exact variant matching is also okay:

```rust
if let ARef::B(b) = obj {
    // obj is exactly B, because B is final
}
```

But for non-final classes, use class-id hierarchy or `Option` base-view helpers.

---

## 8. Global `Object` reference enum

If you want one enum representing all Java objects, generate:

```rust
pub enum JavaObj {
    A(classes.A),
    B(classes.B),
    C(classes.C),
}
```

Then:

```rust
impl JavaObj {
    pub fn class_id(self: &Self) -> JavaClassId {
        match self {
            JavaObj::A(_) => JavaClassId::A,
            JavaObj::B(_) => JavaClassId::B,
            JavaObj::C(_) => JavaClassId::C,
        }
    }

    pub fn ref_A(self: &Self) -> Option<&classes::A> {
        match self {
            JavaObj::A(a) => Some(a),
            JavaObj::B(b) => Some(&b.base),
            JavaObj::C(c) => Some(&c.base.base),
        }
    }

    pub fn ref_B(self: &Self) -> Option<&classes::B> {
        match self {
            JavaObj::A(_) => None,
            JavaObj::B(b) => Some(b),
            JavaObj::C(c) => Some(&c.base),
        }
    }

    pub fn ref_C(self: &Self) -> Option<&classes::C> {
        match self {
            JavaObj::A(_) => None,
            JavaObj::B(_) => None,
            JavaObj::C(c) => Some(c),
        }
    }
}
```

Java:

```java
Object o = new C();

if (o instanceof B) {
    B b = (B) o;
}
```

becomes:

```rust
let o: JavaObj = JavaObj::C(...);

if is_subclass_of(o.class_id(), JavaClassId::B) {
    if let Some(b) = o.ref_B() {
        // ...
    }
}
```

If the static type is not `Object` but `A`, you can use `ARef` instead of `JavaObj`. That gives the compiler more help and avoids unnecessary `Option`s for methods that are guaranteed valid for that static type.

---

## 9. You may want per-static-type view enums

For Java static type `A`:

```rust
enum ARef {
    A(classes.A),
    B(classes.B),
    C(classes.C),
}
```

For Java static type `B`:

```rust
enum BRef {
    B(classes.B),
    C(classes.C),
}
```

For Java static type `C`:

```rust
enum CRef {
    C(classes.C),
}
```

Then Java:

```java
B obj = new C();
obj.m2();
```

becomes:

```rust
let obj: BRef = BRef::C(...);
obj.m2();
```

and downcast:

```java
((C) obj).e = 42;
```

becomes:

```rust
if let CRef::C(c) = obj {
    c.e = 42;
}
```

This is very Java-like at the use site. The cost is that you generate more view enums.

A practical strategy:

- Use concrete structs for final leaf classes when no dynamic behavior is needed.
- Use view enums for classes that can be used polymorphically.
- Use `JavaObj` if you need one universal object type for `Object` variables, `getClass()`, reflection, or unknown downcasts.
- Use traits for Java interfaces if you want interface polymorphism.
- Use closed enums for known class hierarchies.

---

## 10. Shared mutable references in the enum model

If Java aliases an object, the closed enum can be wrapped:

```rust
let obj1: Rc<RefCell<ARef>> = Rc::new(RefCell::new(ARef::C(...)));
let obj2 = obj1.clone();
```

Both Java references now point to the same Rust enum value.

For mutation:

```rust
if let Some(c) = obj2.borrow_mut().mut_C() {
    c.e = 42;
}
```

You have to be careful with `RefCell` borrow durations, especially when downcasting. But conceptually, the object is:

```rust
Rc<RefCell<JavaViewEnum>>
```

not necessarily:

```rust
Rc<RefCell<ConcreteClassStruct>>
```

because the view enum carries both the concrete fields and the class tag.

---

## Main takeaway

In the closed enum solution, Java class ids are basically:

```rust
enum JavaClassId { A, B, C, ... }
```

plus generated subclass relations.

And Java object references for a static type are:

```rust
enum SomeRef {
    A(A::Class),
    B(B::Class),
    C(C::Class),
}
```

Then:

```java
obj instanceof B
```

can become:

```rust
is_subclass_of(obj.class_id(), JavaClassId::B)
```

and:

```java
B b = (B) obj;
b.d = 42;
```

can become:

```rust
if let Some(b) = obj.mut_B() {
    b.d = 42;
}
```

The enum discriminant gives you the exact concrete class. The `JavaClassId` enum plus generated parent/interface tables give you Java subtype semantics.