fn main() {
    println!("cargo::rerun-if-changed=native");
    let oidn = "/opt/homebrew/opt/open-image-denoise";
    cc::Build::new().cpp(true).std("c++20").flag("-fobjc-arc").opt_level(3).warnings(false)
        .include(format!("{oidn}/include")).file("native/renderer.mm").compile("renderer");
    println!("cargo::rustc-link-search={oidn}/lib");
    println!("cargo::rustc-link-lib=OpenImageDenoise");
    println!("cargo::rustc-link-arg=-Wl,-rpath,{oidn}/lib");
    for f in ["Metal", "Foundation", "CoreText", "CoreGraphics"] { println!("cargo::rustc-link-lib=framework={f}"); }
}
