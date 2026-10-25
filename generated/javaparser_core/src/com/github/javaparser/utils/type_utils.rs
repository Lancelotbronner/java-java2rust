use crate::com::github::javaparser::ast::type::PrimitiveType::Primitive;
use crate::com::github::javaparser::ast::type::VoidType;
use java::lang::reflect::Method;
use java::util::Optional;

pub struct TypeUtils;

impl TypeUtils {
	/*
	     * Returns the method descriptor (https://docs.oracle.com/javase/specs/jvms/se8/html/jvms-4.html#jvms-4.3.3)
	     * The method descriptor for the method: {@code Object m(int i, double d, Thread t) {...}}
	     * is {@code (IDLjava/lang/Thread;)Ljava/lang/Object;}
	     * Note that the internal forms of the binary names of Thread and Object are used.
	     */
	pub fn get_method_descriptor(method: &/* Java */ java::lang::reflect::Method /**/) -> String {
		let string_builder: StringBuilder = StringBuilder::new();
		string_builder.append("(");
		for parameter in method.getParameterTypes() {
			com::github::javaparser::utils::type_utils::TypeUtils::append_descriptor(parameter, string_builder);
		}
		string_builder.append(")");
		com::github::javaparser::utils::type_utils::TypeUtils::append_descriptor(&method.getReturnType(), string_builder);
		return string_builder.toString();
	}

	fn append_descriptor(clazz: &/* Java */ java::lang::Class /**/, string_builder: &/* Java */ java::lang::StringBuilder /**/) {
		let mut current_class: Class<?> = clazz;
		while current_class.isArray() {
			string_builder.append("[");
			current_class = current_class.getComponentType();
		}
		if current_class.isPrimitive() {
			let descriptor: String = com::github::javaparser::utils::type_utils::TypeUtils::get_primitive_type_descriptor(current_class);
			string_builder.append(descriptor);
		} else {
			string_builder.append("L").append(&current_class.getName().replace(".", "/")).append(";");
		}
	}

	pub fn get_primitive_type_descriptor(clazz: &/* Java */ java::lang::Class /**/) -> String {
		if clazz == Void::TYPE || clazz == Void.class {
			return VoidType::new().to_descriptor();
		}
		let class_name: String = clazz.getSimpleName();
		let mut prim: Optional<Primitive> = Primitive::by_type_name(class_name);
		if prim.isPresent() {
			return prim.get().to_descriptor();
		}
		prim = Primitive::by_boxed_type_name(class_name);
		return prim.map(|p_type| p_type.to_descriptor()).orElseThrow(|| IllegalArgumentException::new(&String::format("Unknown primitive type \"%s\"", class_name)));
	}
}