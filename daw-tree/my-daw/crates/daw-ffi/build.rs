fn main() {
    // Точка расширения для автогенерации C# P/Invoke обёрток через `csbindgen`:
    //
    // csbindgen::Builder::default()
    //     .input_extern_file("src/engine_api.rs")
    //     .input_extern_file("src/project_api.rs")
    //     .input_extern_file("src/telemetry_api.rs")
    //     .csharp_dll_name("daw_ffi")
    //     .csharp_namespace("MyDaw.Interop")
    //     .generate_csharp_file("../../ui-avalonia/MyDaw.Interop/NativeMethods.g.cs")
    //     .unwrap();
}
