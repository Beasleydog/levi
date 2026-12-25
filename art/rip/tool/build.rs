use std::process::Command;
// the app's own shader with a cloth weave added: see patch below
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../../src/win/shader.hlsl");
    println!("cargo:rerun-if-changed=cloth.hlsl");
    let out = std::env::var("OUT_DIR").unwrap();
    let mut s = std::fs::read_to_string("../../../src/win/shader.hlsl").unwrap().replace("\r\n", "\n");
    let cloth = std::fs::read_to_string("cloth.hlsl").unwrap();
    let mut sub = |a: &str, b: &str| { assert!(s.contains(a), "{a}"); s = s.replacen(a, b, 1); };
    sub("float3 at : AT; };", "float3 at : AT; float2 cl : CLOTH; };");
    sub("    o.c = i.c; o.m = i.m;", "    o.cl = float2(i.b.x + 256. * i.b.y, i.b.z + 256. * i.b.w) / 4096;\n    o.c = i.c; o.m = i.m;");
    sub("float4 ps(VO i)", &format!("{cloth}\nfloat4 ps(VO i)"));
    sub("    float l = i.c.w < -.5", "    if (opt.x == 0 && tint.w > 7) cloth(i.cl, i.at, tint.w, i.m.z, col, n);\n    if (opt.x == 0 && tint.w > 7) i.m.z = 0;\n    float l = i.c.w < -.5");
    std::fs::write(format!("{out}/s.hlsl"), &s).unwrap();
    let mut kits: Vec<_> = std::fs::read_dir(r"C:\Program Files (x86)\Windows Kits\10\bin").unwrap().flatten().map(|d| d.path().join(r"x64\fxc.exe")).filter(|p| p.exists()).collect();
    kits.sort();
    for (e, p) in [("vs", "vs_5_0"), ("ps", "ps_5_0"), ("qvs", "vs_5_0"), ("qps", "ps_5_0")] {
        let r = Command::new(kits.last().unwrap()).args(["/nologo", "/O3", "/T", p, "/E", e, "/Fo", &format!("{out}/{e}.cso"), &format!("{out}/s.hlsl")]).output().unwrap();
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    }
}
