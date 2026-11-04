use javaparser_core::com::github::javaparser::utils::Pair;
use java::util::ArrayList;
use java::util::List;
use java::util::Optional;
use javassist::CtClass;
use javassist::bytecode::ClassFile;
use javassist::bytecode::ConstPool;

pub struct JavassistModuleHelper;

impl JavassistModuleHelper {
	pub const MODULE_INFO_CLASS_NAME: java::lang::String = "module-info";
}