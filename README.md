# WITRN K2 Tool

USB PD 协议分析工具，适配 WITRN K2 USB 测试仪。

## 功能

- 实时电压/电流/功率监控与图表
- USB PD 报文解析（Source_Capabilities、Request、VDM 等）
- PDO 档位信息可视化
- EPR PPS/AVS 支持
- 线缆信息识别
- 数据录制与 CSV 导入/导出

## 技术栈

- 前端：Vue 3 + TypeScript + ECharts + Pinia
- 后端：Rust + Tauri 2
- USB HID 通信

## 开发

```bash
npm install
npm run tauri dev
```

## 构建

```bash
npm run tauri build
```
