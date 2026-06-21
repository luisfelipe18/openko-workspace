use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub async fn check_version(host: &str, port: u16, current_version: u16) -> Result<u16, String> {
    let addr = format!("{}:{}", host, port);
    println!("Connecting to TCP server at {}...", addr);
    
    let mut stream = TcpStream::connect(&addr).await.map_err(|e| e.to_string())?;
    
    // Construct Payload: Opcode(0x01) + Version(2 bytes)
    let mut payload = vec![0x01]; // opcode
    payload.extend_from_slice(&current_version.to_le_bytes());
    
    let payload_size = payload.len() as u16;
    
    // Construct Frame: [0xAA, 0x55] + [size] + [payload] + [0x55, 0xAA]
    let mut req = vec![0xAA, 0x55];
    req.extend_from_slice(&payload_size.to_le_bytes());
    req.extend_from_slice(&payload);
    req.extend_from_slice(&[0x55, 0xAA]);

    stream.write_all(&req).await.map_err(|e| e.to_string())?;
    
    // Read response Header
    let mut header = [0u8; 2];
    let _n = stream.read_exact(&mut header).await.map_err(|e| e.to_string())?;
    if header != [0xAA, 0x55] {
        return Err("Invalid packet header".to_string());
    }
    
    // Read Size
    let mut size_buf = [0u8; 2];
    stream.read_exact(&mut size_buf).await.map_err(|e| e.to_string())?;
    let size = u16::from_le_bytes(size_buf);
    
    if size < 3 {
        return Err("Packet payload too small".to_string());
    }
    
    // Read Payload
    let mut payload_buf = vec![0; size as usize];
    stream.read_exact(&mut payload_buf).await.map_err(|e| e.to_string())?;
    
    // Read Tail
    let mut tail = [0u8; 2];
    stream.read_exact(&mut tail).await.map_err(|e| e.to_string())?;
    if tail != [0x55, 0xAA] {
        return Err("Invalid packet tail".to_string());
    }
    
    // Parse Payload
    if payload_buf[0] != 0x01 {
        return Err("Unexpected opcode in response".to_string());
    }
    
    let mut latest_version_buf = [0u8; 2];
    latest_version_buf.copy_from_slice(&payload_buf[1..3]);
    let latest_version = u16::from_le_bytes(latest_version_buf);
    
    Ok(latest_version)
}
