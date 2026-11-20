// 修复版：对应 errors/e0425_format_inline_unknown_ident.rs（E0425）。
// 检查：bash tools/check_errors.sh e0425_format_inline_unknown_ident

pub fn demo() {
    let name = "rust";
    println!("hello {name}");
}
