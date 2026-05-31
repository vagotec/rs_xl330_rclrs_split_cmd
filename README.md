# ROS2 Jazzy + Rust rclrs + Zenoh + ROBOTIS XL330-M288-T

## XL330 Control using Custom ROS2 Message

This project controls a ROBOTIS XL330-M288-T servo using:

- ROS2 Jazzy
- Rust
- rclrs
- rustypot
- rmw_zenoh_cpp
- Zenoh Router
- Custom ROS2 Message

---

## Hardware / Servo Configuration

```text
Servo      : ROBOTIS XL330-M288-T
Protocol   : DYNAMIXEL Protocol 2.0
Port       : /dev/ttyACM0
Baudrate   : 57600
Motor ID   : 10
```

---

# Command Interface

```text
string direction
float64 angle
```

```text
l = left
r = right
c = center
```

---

# 1. System Preparation

```bash
sudo apt update
sudo apt install -y git build-essential pkg-config libudev-dev \
libclang-dev python3-pip python3-vcstool
```

# 2. Install Colcon Rust Plugins

```bash
pip install --break-system-packages colcon-cargo colcon-ros-cargo
```

# 3. Create Workspace

```bash
mkdir -p ~/ros2_rust_ws/src
cd ~/ros2_rust_ws/src
```

# 4. Clone ROS2 Rust Repositories

```bash
git clone -b jazzy https://github.com/ros2/common_interfaces.git
git clone -b jazzy https://github.com/ros2/example_interfaces.git
git clone -b jazzy https://github.com/ros2/rcl_interfaces.git
git clone -b jazzy https://github.com/ros2/rosidl_core.git
git clone -b jazzy https://github.com/ros2/rosidl_defaults.git
git clone -b jazzy https://github.com/ros2/unique_identifier_msgs.git
git clone https://github.com/ros2-rust/rosidl_rust.git
```

# 5. Source ROS2

```bash
source /opt/ros/jazzy/setup.bash
```

# 6. Build rosidl_generator_rs

```bash
colcon build --packages-up-to rosidl_generator_rs
source install/setup.bash
```

# 7. Create Interface Package

```bash
ros2 pkg create --build-type ament_cmake xl330_interfaces
```

# 8. XL330Command.msg

File:

```text
xl330_interfaces/msg/XL330Command.msg
```

```text
# l = left
# r = right
# c = center

string direction
float64 angle
```

# 9. package.xml

```xml
<?xml version="1.0"?>
<package format="3">
  <name>xl330_interfaces</name>
  <version>0.1.0</version>

  <buildtool_depend>ament_cmake</buildtool_depend>
  <build_depend>rosidl_default_generators</build_depend>
  <exec_depend>rosidl_default_runtime</exec_depend>

  <member_of_group>rosidl_interface_packages</member_of_group>
</package>
```

# 10. CMakeLists.txt

```cmake
cmake_minimum_required(VERSION 3.8)
project(xl330_interfaces)

find_package(ament_cmake REQUIRED)
find_package(rosidl_default_generators REQUIRED)

rosidl_generate_interfaces(${PROJECT_NAME}
  "msg/XL330Command.msg"
)

ament_export_dependencies(rosidl_default_runtime)
ament_package()
```

# 11. Build Interface Package

```bash
colcon build --packages-select xl330_interfaces
source install/setup.bash
```

# 12. Create Rust Package

```bash
cargo new rs_xl330_rclrs_split_cmd
cd rs_xl330_rclrs_split_cmd
```

# 13. Rust package.xml

```xml
<?xml version="1.0"?>
<package format="3">
  <name>rs_xl330_rclrs_split_cmd</name>
  <version>0.1.0</version>

  <buildtool_depend>ament_cargo</buildtool_depend>

  <depend>rclrs</depend>
  <depend>xl330_interfaces</depend>

  <export>
    <build_type>ament_cargo</build_type>
  </export>
</package>
```

# 14. Cargo.toml

```toml
[package]
name = "rs_xl330_rclrs_split_cmd"
version = "0.1.0"
edition = "2024"

[[bin]]
name = "xl330_split_cmd_node"
path = "src/main.rs"

[dependencies]
rclrs = "0.7"
xl330_interfaces = { path = "../../install/xl330_interfaces/share/xl330_interfaces/rust" }
rustypot = "1.5.0"
serialport = "4.6"
```

# 15. main.rs

```rust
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
        .open()?;

    let serial_port = Arc::new(Mutex::new(serial_port));

    let serial_port_cb = Arc::clone(&serial_port);
    let dph_cb = Arc::clone(&dph);

    let _subscription = node.create_subscription(
        "/xl330_command",
        move |msg: XL330Command| {
            let mut port = serial_port_cb.lock().unwrap();

            let current_pos =
                xl330::read_present_position(&dph_cb, port.as_mut(), MOTOR_ID)
                    .unwrap();

            let target_pos = match msg.direction.as_str() {
                "l" => current_pos + deg_to_rad(msg.angle),
                "r" => current_pos - deg_to_rad(msg.angle),
                "c" => 0.0,
                _ => return,
            };

            xl330::write_goal_position(
                &dph_cb,
                port.as_mut(),
                MOTOR_ID,
                target_pos,
            ).unwrap();
        },
    )?;

    executor.spin(SpinOptions::default()).first_error()?;
    Ok(())
}
```

# 16. USB Permissions

```bash
sudo usermod -aG dialout $USER
newgrp dialout
```

# 17. Build Rust Package

```bash
colcon build --packages-select rs_xl330_rclrs_split_cmd
source install/setup.bash
```

# 18. Start Zenoh Router

```bash
ros2 run rmw_zenoh_cpp rmw_zenohd
```

# 19. Start Node

```bash
export RMW_IMPLEMENTATION=rmw_zenoh_cpp
ros2 run rs_xl330_rclrs_split_cmd xl330_split_cmd_node
```

# 20. Send Commands

```bash
ros2 topic pub --once /xl330_command xl330_interfaces/msg/XL330Command "{direction: 'l', angle: 30.0}"
```

```bash
ros2 topic pub --once /xl330_command xl330_interfaces/msg/XL330Command "{direction: 'r', angle: 30.0}"
```

```bash
ros2 topic pub --once /xl330_command xl330_interfaces/msg/XL330Command "{direction: 'c', angle: 0.0}"
```

# 21. Debug

```bash
ros2 topic list
ros2 topic info /xl330_command
ros2 interface show xl330_interfaces/msg/XL330Command
ls -l /dev/ttyACM0
sudo lsof /dev/ttyACM0
```

# 22. Successfully Tested Workflow

```text
Terminal 1:
Zenoh Router

Terminal 2:
Rust Node

Terminal 3:
ROS2 Publisher

Commands:
l = left
r = right
c = center
```
