/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:05.691147
+ Revised: 	2026/12/28 02:18:27.277816
*/

//! Gives the Windows program its icon and its name.

fn main() {
    println!("cargo:rerun-if-changed=../../../assets/brand/siltir.ico");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_none() || !cfg!(windows) {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("../../../assets/brand/siltir.ico");
    resource.set("ProductName", "Siltir").set("FileDescription", "Siltir");
    resource.set("CompanyName", "Breren");
    resource.set("LegalCopyright", "© 2026 Ran#. PayBack License v2.1");
    if let Err(error) = resource.compile() {
        println!("cargo:warning=the icon could not be added: {error}");
    }
}
