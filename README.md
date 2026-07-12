# WITRN K2 Tool

WITRN K2 上位机 — USB PD 协议嗅探与电气数据采集工具。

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

## 参考项目

- [PD Sniffer](https://k2.170721.xyz/) — 前端界面参考
- [LineResistanceHost_WinUI](https://github.com/RyuhungLiu/LineResistanceHost_WinUI) — C# WinUI 线阻测试上位机
