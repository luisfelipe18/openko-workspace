use suppaftp::types::FileType;


pub async fn download_patch(
    ftp_server: &str,
    ftp_path: &str,
    patch_name: &str,
    save_path: &str,
) -> Result<(), String> {
    let ftp_dir = ftp_path.to_string();
    let name = patch_name.to_string();
    let dest_file_path = format!("{}/{}", save_path, patch_name);
    
    let addr = format!("{}:21", ftp_server);
    println!("Connecting to FTP server at {}...", addr);

    tokio::task::spawn_blocking(move || -> Result<(), String> {
        let mut ftp_stream = suppaftp::FtpStream::connect(addr)
            .map_err(|e| format!("Failed to connect to FTP: {}", e))?;

        ftp_stream.login("anonymous", "anonymous")
            .map_err(|e| format!("FTP login failed: {}", e))?;

        if !ftp_dir.is_empty() && ftp_dir != "/" {
            ftp_stream.cwd(&ftp_dir)
                .map_err(|e| format!("Failed to change directory: {}", e))?;
        }

        ftp_stream.transfer_type(FileType::Binary)
            .map_err(|e| format!("Failed to set binary mode: {}", e))?;

        let mut reader = ftp_stream.retr_as_stream(&name)
            .map_err(|e| format!("Failed to retrieve file {}: {}", name, e))?;

        let mut file = std::fs::File::create(&dest_file_path)
            .map_err(|e| format!("Failed to create local file: {}", e))?;

        std::io::copy(&mut reader, &mut file)
            .map_err(|e| format!("Error writing to file: {}", e))?;

        let _ = ftp_stream.quit();
        Ok(())
    }).await.map_err(|e| e.to_string())??;

    println!("Patch {} downloaded successfully.", patch_name);

    Ok(())
}
