cargo build --package app
# 简写
cargo build -p app
cargo check -p app

# 分区表
https://github.com/esp-rs/esp-idf-part

https://github.com/katyo/esp-partition-table/tree/master


# 编译
cargo build --release

# 烧录
espflash flash ./target/xtensa-esp32s3-none-elf/release/app --monitor -s 16mb

#
https://github.com/probe-rs/probe-rs/blob/687c6672fd9c242e3623615927b4c87adfb6552d/probe-rs-tools/src/bin/probe-rs/cmd/cargo_embed/config/default.toml


https://github.com/esp-rs/esp-hal

https://docs.espressif.com/projects/rust/


# print demo
https://github.com/opsnull/rust-slint-printdemo


https://github.com/psytraxx/s3-display-amoled-touch-rs/tree/main


# 硬件资料
https://github.com/espressif/esp-box/blob/master/docs/hardware_overview/esp32_s3_box_3/hardware_overview_for_box_3_cn.md


# 项目地址
https://github.com/slint-ui/slint/tree/master/demos/printerdemo_mcu


# muc 驱动支持
https://github.com/slint-ui/slint/tree/master/examples/mcu-board-support

https://github.com/slint-ui/slint/blob/master/examples/mcu-board-support/Cargo.toml


# 引导
https://docs.espressif.com/projects/esp-idf/zh_CN/stable/esp32/api-guides/bootloader.html


# probe-rs-debug  debug
https://github.com/psytraxx/s3-display-amoled-touch-rs/blob/4cc07c4ec0b3514de32522bb5f95f3fa60820d2d/.vscode/launch.json
//https://github.com/Navelwriter/rp2350-rust-template/blob/5142202cf0e024e5b1cb0f4a7a01b42a21ee8bdd/cargo-generate/launch.json#


# 烧录指定固件
probe-rs run --chip=esp32s3 target/xtensa-esp32s3-none-elf/debug/app

# 查看协议 
probe-rs info --protocol jtag


# embassy
https://github.com/claudiomattera/esp32c3-embassy/tree/master
https://github.com/claudiomattera/esp32c3-embassy/blob/master/display.jpg
https://github.com/giomf/AM03127-Controller/tree/main
https://github.com/ImplFerris/esp32-projects/tree/31231ce737801b3f185e5f9d7efa04e961efa0f3/wifi-webfetch



# defmt
https://github.com/Jerry1098/esp32c6_examples/tree/3c9851320eeab20d762c67ae0dc60344f7e517c7/defmt