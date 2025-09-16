{
    "version": "0.2.0",
    "configurations": [
        {
            "name": "launch",
            "type": "probe-rs-debug",             //使用 probe-rs 作为调试适配器
            "request": "launch",                 // launch：编译、烧录并启动调试会话   
            "cwd": "${workspaceFolder}",
            "chip": "esp32s3",                   //定目标芯片为 ESP32-S3，调试器会加载对应的芯片描述和寄存器信息
            "probe": "VID:PID:<Serial>",         // 指定调试器的 USB 标识符
            "flashingConfig": {                  // 烧录配置
                "flashingEnabled": true,         // true：启用烧录
                "haltAfterReset": true,          // 烧录后暂停程序执行，等待调试器连接
                "formatOptions": {
                    "binaryFormat": "idf"        //指定二进制格式为 ESP-IDF 专用格式（支持分区表、引导加载程序等）
                }
            },
            "coreConfigs": [                     // 内核配置（ESP32-S3 是双核处理器）
                {
                    "coreIndex": 0,      //是双核芯片，但此处仅配置了核心 0（coreIndex: 0）进行调试 如需同时调试两个核心，可添加第二个 coreConfig 并设置 coreIndex: 1
                    "programBinary": "target/xtensa-esp32s3-none-elf/debug/app", //指定要调试的二进制文件路径，这里指向 Rust 编译生成的调试版本
                    "svdFile": "${workspaceFolder}/esp32s3.svd" //用于在调试时显示外设寄存器。注意这里写的是 esp32c3.svd，可能需要修改为 esp32s3.svd 以匹配芯片型号
                }
            ]
        },
        {
            "name": "attach",
            "type": "probe-rs-debug",
            "request": "attach",        //连接到已运行的程序进行调试（无需重新烧录）
            "cwd": "${workspaceFolder}",
            "chip": "esp32s3",           
            "coreConfigs": [
                {
                    "coreIndex": 0,
                    "programBinary": "target/xtensa-esp32s3-none-elf/debug/app", 
                }
            ]
        }
    ]
}
