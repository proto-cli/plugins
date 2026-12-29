use clap::Parser;
use std::{path::{Path, PathBuf}, process::Command};

#[derive(Parser)]
#[command(name="upload", about="Upload a file or zipped folder")]
struct Cli {
    path: PathBuf,
    #[arg(short='p', long="provider", default_value="nekobox", value_parser=["nekobox", "bashupload", "fileio", "tmpfiles"])]
    provider: String,
}
fn main() {
    let cli=Cli::parse();
    if let Err(e)=run(&cli.path,&cli.provider) { eprintln!("upload: {e}"); std::process::exit(1); }
}
fn run(path:&Path, provider:&str)->Result<(),String>{
    if !path.exists(){return Err(format!("path does not exist: {}",path.display()));}
    let mut temp=None;
    let file=if path.is_dir(){
        let out=std::env::temp_dir().join(format!("proto-upload-{}.zip",std::process::id()));
        let status=Command::new("zip").args(["-qr"]).arg(&out).arg(".").current_dir(path).status().map_err(|e|format!("zip is required for folders: {e}"))?;
        if !status.success(){return Err("zip failed".into());} temp=Some(out.clone()); out
    }else{path.to_path_buf()};
    let endpoint=match provider {"nekobox"=>"https://nekobox.root-workspace.net/upload","bashupload"=>"https://bashupload.com","fileio"=>"https://file.io","tmpfiles"=>"https://tmpfiles.org/api/v1/upload",_=>unreachable!()};
    let mut c=Command::new("curl"); c.args(["-fsSL","--connect-timeout","10","--max-time","600"]);
    if provider=="bashupload" {c.arg("-T").arg(&file).arg(endpoint);} else {c.arg("-F").arg(format!("file=@{}",file.display())).arg(endpoint);}
    let output=c.output().map_err(|e|format!("curl is required: {e}"))?;
    if !output.status.success(){return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());}
    let body=String::from_utf8_lossy(&output.stdout);
    let url=if provider=="nekobox" {let v:serde_json::Value=serde_json::from_str(&body).map_err(|e|format!("invalid Nekobox response: {e}"))?;format!("https://nekobox.root-workspace.net{}",v["url"].as_str().ok_or("response did not include url")?)} else if provider=="fileio" {serde_json::from_str::<serde_json::Value>(&body).ok().and_then(|v|v["link"].as_str().map(str::to_owned)).ok_or("file.io response did not include link")?} else if provider=="tmpfiles" {serde_json::from_str::<serde_json::Value>(&body).ok().and_then(|v|v["data"]["url"].as_str().map(str::to_owned)).ok_or("tmpfiles response did not include url")?} else {body.lines().find(|l|l.contains("https://")).and_then(|l|l.split_whitespace().find(|w|w.starts_with("https://"))).ok_or("bashupload response did not include URL")?.to_owned()};
    println!("{url}"); if let Some(p)=temp {let _=std::fs::remove_file(p);} Ok(())
}
