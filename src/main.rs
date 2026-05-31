use rclrs::*;
use rustypot::{servo::dynamixel::xl330, DynamixelProtocolHandler};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use xl330_interfaces::msg::XL330Command;

const PORT_NAME: &str = "/dev/ttyACM0";
const BAUDRATE: u32 = 57_600;
const MOTOR_ID: u8 = 10;

fn deg_to_rad(deg: f64) -> f64 {
    deg * std::f64::consts::PI / 180.0
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let context = Context::default_from_env()?;
    let mut executor = context.create_basic_executor();
    let node = executor.create_node("xl330_split_cmd_node")?;

    let dph = Arc::new(DynamixelProtocolHandler::v2());

    let serial_port = serialport::new(PORT_NAME, BAUDRATE)
        .timeout(Duration::from_millis(100))
        .open()
        .expect("Failed to open serial port");

    let serial_port = Arc::new(Mutex::new(serial_port));

    {
        let mut port = serial_port.lock().unwrap();

        xl330::write_torque_enable(&dph, port.as_mut(), MOTOR_ID, true)
            .expect("Failed to enable torque");

        let pos = xl330::read_present_position(&dph, port.as_mut(), MOTOR_ID)
            .expect("Failed to read current position");

        println!("XL330 ready");
        println!("Port: {PORT_NAME}");
        println!("Baudrate: {BAUDRATE}");
        println!("Motor ID: {MOTOR_ID}");
        println!("Current position: {pos} rad");
        println!("Listening on /xl330_command");
        println!("Commands:");
        println!("  l + angle = move left relative");
        println!("  r + angle = move right relative");
        println!("  c + angle = move to center, angle is ignored");
    }

    let serial_port_cb = Arc::clone(&serial_port);
    let dph_cb = Arc::clone(&dph);

    let _subscription = node.create_subscription(
        "/xl330_command",
        move |msg: XL330Command| {
            println!("Received direction: {}", msg.direction);
            println!("Received angle: {}", msg.angle);

            let direction = msg.direction.trim().to_lowercase();
            let angle_rad = deg_to_rad(msg.angle);

            let mut port = serial_port_cb.lock().unwrap();

            let current_pos =
                xl330::read_present_position(&dph_cb, port.as_mut(), MOTOR_ID)
                    .expect("Failed to read position");

            let target_pos = match direction.as_str() {
                "l" => current_pos + angle_rad,
                "r" => current_pos - angle_rad,
                "c" => 0.0,
                _ => {
                    println!("Invalid direction. Use only: l, r, c");
                    return;
                }
            };

            println!("Current: {current_pos} rad");
            println!("Target : {target_pos} rad");

            xl330::write_goal_position(&dph_cb, port.as_mut(), MOTOR_ID, target_pos)
                .expect("Failed to write goal position");
        },
    )?;

    executor.spin(SpinOptions::default()).first_error()?;

    Ok(())
}
