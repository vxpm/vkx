use std::env;
use std::fmt::Write;
use std::path::{Path, PathBuf};

use convert_case::Casing;
use regex::Regex;

#[derive(Debug)]
struct ParseCallbacks {
    doc_link_regex: Regex,
    doc_variant_regex: Regex,
    doc_code_regex: Regex,
    doc_params_regex: Regex,
    doc_brief_regex: Regex,
    doc_struct_regex: Regex,
    doc_ref_regex: Regex,
    doc_deprecated_regex: Regex,
    doc_warning_regex: Regex,
    doc_note_regex: Regex,
    doc_func_regex: Regex,
}

impl ParseCallbacks {
    fn new() -> Self {
        let doc_link_regex = Regex::new(r"#(Vma|vma)(?<item>[\w]*)").unwrap();
        let doc_variant_regex = Regex::new(r"#VMA_(?<item>[\w]*)").unwrap();
        let doc_code_regex = Regex::new(r"\\(code|endcode)").unwrap();
        let doc_params_regex = Regex::new(r"\\param(\[out\])?").unwrap();
        let doc_brief_regex = Regex::new(r"\\brief").unwrap();
        let doc_struct_regex = Regex::new(r"\\struct (?:\w)+").unwrap();
        let doc_ref_regex = Regex::new(r"\\ref (?<item>[\w]*)").unwrap();
        let doc_deprecated_regex = Regex::new(r"\\deprecated").unwrap();
        let doc_warning_regex = Regex::new(r"\\warning").unwrap();
        let doc_note_regex = Regex::new(r"\\note").unwrap();
        let doc_func_regex = Regex::new(r"vma([\w]*)\(\)").unwrap();

        Self {
            doc_link_regex,
            doc_variant_regex,
            doc_code_regex,
            doc_params_regex,
            doc_brief_regex,
            doc_struct_regex,
            doc_ref_regex,
            doc_deprecated_regex,
            doc_warning_regex,
            doc_note_regex,
            doc_func_regex,
        }
    }
}

impl bindgen::callbacks::ParseCallbacks for ParseCallbacks {
    fn item_name(&self, item_info: bindgen::callbacks::ItemInfo) -> Option<String> {
        match item_info.kind {
            bindgen::callbacks::ItemKind::Type => Some(
                item_info
                    .name
                    .replace("PFN_vma", "Fn")
                    .trim_prefix("Vma")
                    .into(),
            ),
            bindgen::callbacks::ItemKind::Function => Some(
                item_info
                    .name
                    .trim_prefix("vma")
                    .to_case(convert_case::Case::Snake),
            ),
            _ => None,
        }
    }

    fn enum_variant_name(
        &self,
        enum_name: Option<&str>,
        original_variant_name: &str,
        _variant_value: bindgen::callbacks::EnumVariantValue,
    ) -> Option<String> {
        let enum_name = enum_name?;
        let enum_name_snake = enum_name
            .trim_prefix("enum ")
            .trim_suffix("FlagBits")
            .to_case(convert_case::Case::UpperSnake);

        let unprefixed_name = original_variant_name
            .trim_prefix(&enum_name_snake)
            .replace("_FLAG_", "_");
        let clean_name = unprefixed_name.trim_prefix("_").trim_suffix("_BIT");

        Some(clean_name.into())
    }

    fn field_name(&self, info: bindgen::callbacks::FieldInfo<'_>) -> Option<String> {
        Some(info.field_name.to_case(convert_case::Case::Snake))
    }

    fn add_derives(&self, info: &bindgen::callbacks::DeriveInfo<'_>) -> Vec<String> {
        let is_handle = matches!(
            info.name,
            "Allocator"
                | "Allocation"
                | "DefragmentationContext"
                | "Pool"
                | "VirtualAllocation"
                | "VirtualBlock"
        );

        if is_handle {
            vec!["Clone".into(), "Default".into()]
        } else {
            // ensure debug is derived, needed because bindgen wrongly decides some items cannot
            // derive it
            vec!["Debug".into()]
        }
    }

    fn process_comment(&self, comment: &str) -> Option<String> {
        let comment = self.doc_link_regex.replace_all(&comment, "[`$item`]");
        let comment = self.doc_variant_regex.replace_all(&comment, "`VMA_$item`");
        let comment = self.doc_code_regex.replace_all(&comment, "```");
        let comment = self.doc_params_regex.replace_all(&comment, "-");
        let comment = self.doc_brief_regex.replace_all(&comment, "");
        let comment = self.doc_struct_regex.replace_all(&comment, "");
        let comment = self.doc_ref_regex.replace_all(&comment, "`$item`");
        let comment = self
            .doc_deprecated_regex
            .replace_all(&comment, "> **DEPRECATED**");
        let comment = self
            .doc_warning_regex
            .replace_all(&comment, "> **WARNING**");
        let comment = self.doc_note_regex.replace_all(&comment, "> **NOTE**:");

        let mut result = comment.clone().into_owned();
        for func_call in self.doc_func_regex.find_iter(&comment) {
            let snake = func_call
                .as_str()
                .trim_prefix("vma")
                .trim_suffix("()")
                .to_case(convert_case::Case::Snake);

            result = result.replace(func_call.as_str(), &format!("[`{snake}`]"));
        }

        // fix some lists
        let result = result.replace("-#", "- ");
        Some(result)
    }
}

fn write_vma_cpp(path: &Path) {
    let mut src = String::new();

    writeln!(&mut src, "#define VMA_STATIC_VULKAN_FUNCTIONS 0").unwrap();
    writeln!(&mut src, "#define VMA_DYNAMIC_VULKAN_FUNCTIONS 0").unwrap();

    if cfg!(debug_assertions) {
        writeln!(&mut src, "#define VMA_DEBUG_INITIALIZE_ALLOCATIONS 1").unwrap();
        writeln!(&mut src, "#define VMA_DEBUG_MARGIN 16").unwrap();
        writeln!(&mut src, "#define VMA_DEBUG_DETECT_CORRUPTION 1").unwrap();
    }

    writeln!(&mut src, "#define VMA_IMPLEMENTATION").unwrap();
    writeln!(&mut src, "#include \"vk_mem_alloc.h\"").unwrap();

    std::fs::write(path, src).unwrap();
}

fn bindgen(input: &Path, output: &Path) {
    // generate interface header
    let mut header =
        std::fs::read_to_string("./VulkanMemoryAllocator/include/vk_mem_alloc.h").unwrap();
    let impl_start = header.find("#ifdef VMA_IMPLEMENTATION").unwrap();
    header.replace_range(impl_start.., "");
    std::fs::write(input, header).unwrap();

    // generate bindings
    let bindings = bindgen::Builder::default()
        .header(input.to_string_lossy())
        .allowlist_file(input.to_string_lossy())
        .blocklist_item("Vk.*")
        .blocklist_item("VMA_.*")
        .blocklist_item("PFN_vk.*")
        .blocklist_item("VmaAllocationCreateFlags")
        .blocklist_item("VmaAllocatorCreateFlags")
        .blocklist_item("VmaDefragmentationFlags")
        .blocklist_item("VmaPoolCreateFlags")
        .blocklist_item("VmaVirtualAllocationCreateFlags")
        .blocklist_item("VmaVirtualBlockCreateFlags")
        .rustified_enum("VmaMemoryUsage")
        .rustified_enum("VmaDefragmentationMoveOperation")
        .bitfield_enum("VmaAllocatorCreateFlagBits")
        .bitfield_enum("VmaAllocationCreateFlagBits")
        .bitfield_enum("VmaPoolCreateFlagBits")
        .bitfield_enum("VmaDefragmentationFlagBits")
        .bitfield_enum("VmaVirtualBlockCreateFlagBits")
        .bitfield_enum("VmaVirtualAllocationCreateFlagBits")
        .new_type_alias("Allocator")
        .new_type_alias("Allocation")
        .new_type_alias("DefragmentationContext")
        .new_type_alias("Pool")
        .new_type_alias("VirtualAllocation")
        .new_type_alias("VirtualBlock")
        .no_copy("VmaAllocation")
        .no_copy("VmaAllocator")
        .no_copy("VmaDefragmentationContext")
        .no_copy("VmaPool")
        .no_copy("VmaVirtualAllocation")
        .no_copy("VmaVirtualBlock")
        .no_partialeq("VmaDeviceMemoryCallbacks")
        .array_pointers_in_arguments(true)
        .derive_debug(true)
        .derive_default(true)
        .derive_eq(true)
        .derive_hash(true)
        .derive_partialeq(true)
        .generate_cstr(true)
        .merge_extern_blocks(true)
        .parse_callbacks(Box::new(ParseCallbacks::new()))
        .prepend_enum_name(false)
        .translate_enum_integer_types(true)
        .use_core()
        .generate()
        .expect("Unable to generate bindings");

    bindings.write_to_file(output).unwrap();
}

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let cpp_path = out_dir.join(if cfg!(debug_assertions) {
        "vma_debug.cpp"
    } else {
        "vma_release.cpp"
    });
    let header_path = out_dir.join("vma.h");
    let bindings_path = out_dir.join("bindings.rs");

    // generate source files bindings
    bindgen(&header_path, &bindings_path);
    write_vma_cpp(&cpp_path);

    // compile
    let mut cc = cc::Build::new();
    cc.cpp(true);
    cc.std("c++17");
    cc.file(cpp_path);
    cc.include("./VulkanMemoryAllocator/include");
    cc.warnings(false);
    cc.compile("vma");
}
