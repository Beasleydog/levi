use std::process::Command;
/// Shaders are compiled ahead of time with the Windows SDK's fxc, so the app never loads a compiler.
fn main() {
    println!("cargo:rerun-if-changed=src/win/shader.hlsl");
    println!("cargo:rerun-if-changed=assets");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = std::env::var("OUT_DIR").unwrap();
    let mut kits: Vec<_> = std::fs::read_dir(r"C:\Program Files (x86)\Windows Kits\10\bin").expect("Windows SDK").flatten().map(|d| d.path().join(r"x64\fxc.exe")).filter(|p| p.exists()).collect();
    kits.sort();
    let fxc = kits.pop().expect("fxc.exe in the Windows SDK");
    for (entry, profile) in [("vs", "vs_5_0"), ("ps", "ps_5_0"), ("qvs", "vs_5_0"), ("qps", "ps_5_0")] {
        let r = Command::new(&fxc).args(["/nologo", "/O3", "/T", profile, "/E", entry, "/Fo", &format!("{out}/{entry}.cso"), "src/win/shader.hlsl"]).output().unwrap();
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    }
    embed_resource::compile("assets/app.rc", embed_resource::NONE).manifest_optional().unwrap();
}
