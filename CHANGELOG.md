# 更新日志

## v2.1.1（累积更新 · 2026-12-30）

### 连接与记录可靠性
- 修复设备连接自死锁问题，精简界面记录提示文案（去除 `SQLite` / `DB` 等底层技术词）
- 修复运行中直接清空或暂停清空后 PD 报文不再写入数据库的问题：
  - `pd_packets` 的 `(session_id, packet_index)` 增加唯一索引（兼容已有数据库迁移去重）与 `INSERT OR IGNORE`，仅实际插入时才累加 `packet_count`
  - `db_start_session` 在同步握手快照后，按 `packet_index` 升序自动回填内存中已捕获的 PD 报文
  - 前端新增 `sessionEpoch`、过渡锁与在途请求等待机制，防止清空/结束/断开时并发建会话造成孤儿会话或误关新会话
  - 自动模式收到新 PD 报文时即触发建会话（不误改主页电流曲线的「录制中」状态，空载且无报文时不创建空会话）
- 抽取统一 `useSessionActions.ts` 联动主页与日志页的「清空 / 结束」归档逻辑；修复自动模式清空后自动开始失效、手动模式计时卡 `00:00` 及倒计时归零状态
- 加固后端与配置安全性：连接时不强建空会话、`hid.rs` 过滤无效 RDO 并限制排空上限、连接时重置分片缓冲、TOML 原子写入使用唯一临时文件名、数据库备份防误覆盖与 WAL 初始化调整、移除静默吞错的空 `catch`
- 调整为单设备自动连接首台检测到的设备；增强 F5 刷新后的时钟/状态恢复与卸载清理

### 协议解析与厂商识别
- 扩展 **USB PD 3.2** 消息识别：修正 Extended 消息号 `6`（`Get_Manufacturer_Info`）与 `15`（`Sink_Capabilities_Extended`），补充 `FR_Swap`、`Data_Reset`、`Get_Source_Info`、`Get_Revision`、`Security_*`、`Firmware_Update_*` 等消息
- 新增 **DisplayPort Alt Mode（`SVID 0xFF01`）** 解码：支持 `Discover SVIDs` / `Discover Modes` / `DP Capabilities` / `DP Status` / `Attention` / `DP Configure`、`Pin A–F` 及 `HPD` / `IRQ_HPD`
- 新增多项结构化字段解析（`Enter_USB`、`Alert`、`BIST`、`Battery_Status`、`Source_Info`、`Revision`、`EPR_Mode`、`SCEDB`、`Manufacturer_Info`、`Status`、`PPS_Status`、`Battery_Capabilities`、`Country_Info`、`Country_Codes`、`Extended_Control`）
- 新增**充电头（Source）**身份与能力解析，综合 `Discover Identity` / `SCEDB` / `Manufacturer_Info` 并保留已有 `HW` / `FW` 信息
- 修复多项底层解码细节：按 `2 + bytes[1]` 截断 HID 帧、`AMA VDO` `vconn_req`/`vbus_req` 极性、`Product VDO` 的 `PID`/`bcdDevice` 格式、`EPR AVS RDO` 掩码、分片重组竞态隔离与越界校验、Active Cable 端接、非结构化 VDM 等；线缆功率统一仅显示支持的最大值（如 `240W`）
- 重建纯净 UTF-8 **厂商库（`12,063` 条）**，全界面统一经由 `lookupVendor()` 解析并移除硬编码 `svid_name`；自动去除常见国际公司法律后缀（如 `Co., Ltd.`、`Ltd.`、`Inc.`、`Corp.`、`LLC`、`GmbH & Co. KG` 等），保留 `VID 0x0000` 如实显示以方便白牌线材测试

### 界面、交互与动效
- 维持无色极简仪表风格，重绘并统一各页面卡片、弹窗、空状态与二级菜单排版
- 左侧栏统一为对称双字导航（`主页` / `日志` / `线阻` / `历史` / `设置`）并添加平滑滑动指示条，底部恢复亮/暗主题快捷切换按钮
- 新增基于 View Transition 圆形 `clip-path` 的**无时差主题切换动效**，以及轻量页面/弹窗过渡动画
- **折线图交互重构**：移除默认框选工具栏图标，改为左键拖动平移、滚轮与捕获阶段 `Ctrl + 滚轮` 鼠标中心缩放、右键框选区间、右键单击清除与 `重置视图`；「区间均值」卡片精简为仅显示最终 V/A/W 数值
- **日志页精简**：移除冗余「数据线」标签（保留充电头与 DP），工具栏统一双字（`导入` / `粘贴` / `导出` / `清空`）；「清空 / 删除」改为默认中性色、悬停提示浅红
- 修复单边插线时 `CC1` / `CC2` 指示误闪烁（增加 `VBUS >= 3.0V`、有效电压区间、互斥与 250ms 防抖）
- 统一全站界面文案（修正「线组 → 线阻」「正负极 → VBUS / GBUS」等）

### 图标、构建与工程
- 重绘适配深浅主题的中性碳灰 `K2` 应用图标，修正 `icon.ico` 降序帧排列与 `build.rs` 的 `rerun-if-changed`，解决 Windows 任务栏图标模糊与缓存不更新问题；同步更新网页 favicon
- 升级 `vite.config.ts` 适配 Tauri v2 环境变量（`TAURI_ENV_*`），`.gitignore` 忽略 `data/`、数据库文件与 `k2-settings.toml`

---

## v2.1.0（2026-12-28）

### 默认启用 SQLite 可追溯数据记录（便携存储）
- 新增 WAL 模式 + 后台批量写入 SQLite 引擎，数据库保存至程序根目录 `data/k2-records.db`
- 自动记录会话元数据、每秒电参（平滑值+原始值+CC/D+/D-+协商 PDO+状态）、全部 PD 报文与审计事件时间线
- 新增「记录」历史页面，支持检索、备注/标题编辑、一键回放到主页图表、从原始报文重解析载入 PDO 日志、导出 CSV/JSON 与 `.db` 备份

### 根目录 TOML 配置文件
- 所有应用设置迁移至程序根目录 `k2-settings.toml`（原子写入、首次启动自动生成，彻底移除 `localStorage`）

### 补全 USB PD 3.2 PDO / RDO / EPR 解析
- 修复 Extended 消息号混淆（正确识别 `EPR_Sink_Capabilities`，避免将 SCEDB 误解析为 PDO）
- 修复 Sink Fixed PDO 标志位（`HigherCap` / `FRS`）与 SPR `Request` 中 PPS RDO 判定 bug
- 支持 `Fixed` / `EPR Fixed` / `Battery` / `Variable` / `SPR PPS` / `SPR AVS` / `EPR AVS` 及对应 RDO 结构化解码
- 统一通过 `raw_hex` 批量命令 `parse_pd_packets` 解析（CSV 导入与 SQLite 回放无历史格式包袱）

### 问题修复与显示优化
- 修复切换主题清空图表、暂停闪零、SOP'/SOP'' 角色徽章错位、线阻 `0.0 mΩ` / `≈VBUS` 显示、多设备选择与组件卸载中断采集等已知问题
- 修复 F5 刷新丢失数据（自动从 Rust 后端状态 + SQLite 采样点 + 页面快照恢复现场）
- 保持无色极简风格的同时提高亮/暗双主题文字对比度，优化 1200×720 主页右侧栏排版与 PDO 表格列宽
- 配置 `rust-lld.exe` 链接加速与优化 Cargo 编译 profile，清理冗余文件与未使用依赖

---

## v2.0.5（2026-09-12）

- 修复电压/电流刷新频率与拖动卡顿
