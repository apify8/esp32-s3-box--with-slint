#!/bin/bash

cargo build --release

espflash flash ./target/xtensa-esp32s3-none-elf/release/app --monitor -s 16mb