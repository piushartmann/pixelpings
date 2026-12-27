use async_icmp::{
    Icmpv6,
    message::echo::{EchoId, EchoSeq, IcmpEchoRequest},
    socket::{IcmpSocket, SocketConfig},
};
use rand::seq::SliceRandom;
use std::fs::File;
use std::io::BufReader;
use std::{error, net};

async fn send_ping(ip: net::Ipv6Addr) -> Result<(), Box<dyn error::Error>> {
    let socket = IcmpSocket::<Icmpv6>::new(SocketConfig::default())?;
    let mut echo =
        IcmpEchoRequest::from_fields(EchoId::from_be(100), EchoSeq::from_be(200), b"data");
    socket.send_to(&mut echo, ip).await?;

    Ok(())
}

fn read_image(x: usize, y: usize) -> Image {
    // The decoder is a build for reader and can be used to set various decoding options
    // via `Transformations`. The default output transformation is `Transformations::IDENTITY`.
    let decoder = png::Decoder::new(BufReader::new(File::open("./Mafia-bit.png").unwrap()));
    let mut reader = decoder.read_info().unwrap();
    // Allocate the output buffer.
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    // Read the next frame. An APNG might contain multiple frames.
    let info = reader.next_frame(&mut buf).unwrap();
    // Grab the bytes of the image.
    let buffer = &buf[..info.buffer_size()];
    build_image(x, y, info.height as usize, info.width as usize, buffer)
}

struct Image {
    x: usize,
    y: usize,
    h: usize,
    w: usize,
    array: Vec<u32>,
}

fn build_image(x: usize, y: usize, h: usize, w: usize, buffer: &[u8]) -> Image {
    Image {
        x,
        y,
        h,
        w,
        array: buffer
            .chunks(4)
            .map(|chunk| {
                let [r, g, b, a] = [chunk[0], chunk[1], chunk[2], chunk[3]];
                ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | u32::from(a == 0)
            })
            .collect(),
    }
}

async fn write_pixel(x: u16, y: u16, color: u32) {
    let ip = net::Ipv6Addr::new(
        0x2001,
        0x678,
        0xed0,
        0x1225,
        convert_coord(x),
        convert_coord(y),
        (color >> 16) as u16,
        color as u16,
    );
    send_ping(ip).await.unwrap();
}

fn convert_coord(x: u16) -> u16 {
    let mut value = 0u16;
    let digits = x.to_string();

    for digit in digits.bytes() {
        value = value * 16 + (digit - b'0') as u16;
    }

    value
}

fn shuffled_pixel_order(pixel_count: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..pixel_count).collect();
    order.shuffle(&mut rand::rng());
    order
}

#[tokio::main]
async fn main() {
    let image = read_image(760, 690);
    let mut sent = 0usize;
    let mut last_report = std::time::Instant::now();

    let pixel_count = image.w * image.h;
    let mut pixel_order = shuffled_pixel_order(pixel_count);
    let mut iteration = 0usize;

    loop {
        let current_pixel = pixel_order[iteration];
        iteration += 1;
        if iteration == pixel_count {
            iteration = 0;
            pixel_order.shuffle(&mut rand::rng());
        }

        let pixel_x = current_pixel % image.w;
        let pixel_y = current_pixel / image.w;
        let color = image.array[current_pixel];

        if color & 1 != 0 {
            continue;
        }

        write_pixel(
            (image.x + pixel_x) as u16,
            (image.y + pixel_y) as u16,
            color,
        )
        .await;

        sent += 1;

        let elapsed = last_report.elapsed();
        if elapsed >= std::time::Duration::from_secs(1) {
            println!("{:.2} pings/s", sent as f64 / elapsed.as_secs_f64());
            sent = 0;
            last_report = std::time::Instant::now();
        }
    }
}