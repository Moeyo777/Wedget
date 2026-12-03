// 앱 아이콘 리소스(assets/icon/wedget.res)를 실행 파일에만 링크한다(-bins: cargo test 바이너리는 그대로).
// .res는 assets/icon/make_icon.py가 rc.exe로 미리 만든다 → 빌드에 SDK·새 크레이트가 필요 없다.
fn main() {
    let res = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icon/wedget.res");
    println!("cargo:rerun-if-changed={}", res.display());
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins={}", res.display());
    }
}
