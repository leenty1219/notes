// 修复版：对应 errors/lint_unused_must_use_future.rs（lint unused_must_use）。
// 检查：bash tools/check_errors.sh lint_unused_must_use_future

pub async fn a() {}

pub async fn b() {
    a().await;
}
