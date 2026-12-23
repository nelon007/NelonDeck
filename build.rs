fn main() {
    println!("cargo:rerun-if-changed=icone.ico");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("icone.ico").set("ProductName", "NelonDeck").set("FileDescription", "NelonDeck").set("OriginalFilename", "NelonDeck.exe").set("LegalCopyright", "Nelon");
    r.compile().expect("nao consegui gravar o icone");
}
