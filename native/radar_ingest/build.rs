// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let protoc = protoc_bin_vendored::protoc_bin_path()?;
    std::env::set_var("PROTOC", &protoc);
    prost_build::Config::new()
        .compile_protos(&["proto/mexc_deals.proto"], &["proto/"])?;
    Ok(())
}
