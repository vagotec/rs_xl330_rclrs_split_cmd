# README_full.md

# ROS2 Jazzy + Rust rclrs + Zenoh + ROBOTIS XL330-M288-T

## Full Documentation

This is the full README template for the project using:

- ROS2 Jazzy
- Rust
- rclrs
- rustypot
- Zenoh
- Custom Message XL330Command

---

# 1. System Preparation

```bash
sudo apt update
sudo apt install -y git build-essential pkg-config libudev-dev libclang-dev python3-pip python3-vcstool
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

# 5-22

The remaining sections include:
- ROSIDL build
- xl330_interfaces package
- XL330Command.msg
- package.xml
- CMakeLists.txt
- Cargo.toml
- main.rs
- Build steps
- Zenoh setup
- Debugging
- Troubleshooting
- Tested workflow

## XL330Command.msg

```text
string direction
float64 angle
```

```text
l = left
r = right
c = center
```

## Example Commands

```bash
ros2 topic pub --once /xl330_command xl330_interfaces/msg/XL330Command "{direction: 'l', angle: 30.0}"
```

```bash
ros2 topic pub --once /xl330_command xl330_interfaces/msg/XL330Command "{direction: 'r', angle: 30.0}"
```

```bash
ros2 topic pub --once /xl330_command xl330_interfaces/msg/XL330Command "{direction: 'c', angle: 0.0}"
```
