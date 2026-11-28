//! Chinese (zh_cn) text for the Android shell, whose labels are English literals
//! in the launcher, settings and dialog sources rather than lang keys.
//!
//! `Ui` looks every string up here before it is drawn, so the call sites stay
//! English and a player who switches the language back to English reads the
//! original strings. Keys (`"vulkan"`, file names, pref names) are left alone:
//! only strings that reach the screen are listed.
use std::borrow::Cow;

/// Whether a language code means Chinese (`zh_cn`, `zh_tw`, ...).
pub fn is_chinese(code: &str) -> bool {
    code.starts_with("zh")
}

/// The Chinese for a shell string, or `None` when it has no translation.
pub fn zh(text: &str) -> Option<&'static str> {
    match text {
        "Enabled" => Some("已启用"),
        "Manifest" => Some("清单"),
        "Resolve" => Some("解析"),
        "Metadata" => Some("元数据"),
        "Client JAR" => Some("客户端 JAR"),
        "Download" => Some("下载"),
        "Verify" => Some("校验"),
        "Extract" => Some("解压"),
        "Resume" => Some("继续"),
        "Pause" => Some("暂停"),
        "Cancel" => Some("取消"),
        "Downloading add-on..." => Some("正在下载附加组件…"),
        "Install" => Some("安装"),
        "Downloading Java Edition 26.3 client.jar" => Some("正在下载 Java 版 26.3 客户端 client.jar"),
        "Getting your game ready" => Some("正在准备你的游戏"),
        "Ready" => Some("就绪"),
        "Launching..." => Some("正在启动…"),
        "Play Minecraft 26.3" => Some("游玩 Minecraft 26.3"),
        "Retry installation" => Some("重试安装"),
        "Download Minecraft 26.3" => Some("下载 Minecraft 26.3"),
        "Ready to play" => Some("可以开始游玩"),
        "Your Java worlds" => Some("你的 Java 世界"),
        "Your Java worlds, on Android" => Some("你的 Java 世界，现已登陆安卓"),
        "FPS: 60 Hz Battery" => Some("帧率：60 Hz 省电"),
        "FPS: Max Uncapped (260)" => Some("帧率：最高 不限帧（260）"),
        "FPS: 120 Hz Balanced" => Some("帧率：120 Hz 均衡"),
        "Horizon Mod Engine" => Some("Horizon 模组引擎"),
        "Installed Mods" => Some("已安装模组"),
        "Browse Mods" => Some("浏览模组"),
        "Mods" => Some("模组"),
        "Shader Packs" => Some("光影包"),
        "Resource Packs" => Some("资源包"),
        "Search mods or paste .hmod HTTPS link..." => Some("搜索模组，或粘贴 .hmod 的 HTTPS 链接…"),
        "Search catalog..." => Some("搜索目录…"),
        "Import .hmod" => Some("导入 .hmod"),
        "Search" => Some("搜索"),
        "Open folder" => Some("打开文件夹"),
        "Import file" => Some("导入文件"),
        "Installed" => Some("已安装"),
        "Previous" => Some("上一个"),
        "Next" => Some("下一个"),
        "Replace Existing Control Preset?" => Some("替换已有的控制预设？"),
        "Duplicate names are not allowed. Save to replace the current one?" => Some("不允许重名。保存以替换当前的预设？"),
        "Save" => Some("保存"),
        "Exit Horizon Android?" => Some("退出 Horizon 安卓？"),
        "Exit" => Some("退出"),
        "Loading content catalog..." => Some("正在加载内容目录…"),
        "Port Pack Compiler" => Some("移植包编译器"),
        "Build Native .so" => Some("生成原生 .so"),
        "Native horizon-port-pack Pipeline (In-Process Android)" => Some("原生 horizon-port-pack 流水线（安卓进程内）"),
        "Content Library" => Some("内容库"),
        "Profile File Manager" => Some("配置档案文件管理"),
        "Library" => Some("库"),
        "File Manager" => Some("文件管理"),
        "No local add-ons installed yet" => Some("尚未安装本地附加内容"),
        "No installed add-ons match your filter" => Some("没有符合筛选条件的已安装附加内容"),
        "Import Mod" => Some("导入模组"),
        "Import Pack" => Some("导入资源包"),
        "ACTIVE" => Some("使用中"),
        "Export" => Some("导出"),
        "Delete" => Some("删除"),
        "Import" => Some("导入"),
        "Import Folder" => Some("导入文件夹"),
        "Paste" => Some("粘贴"),
        "Export Folder" => Some("导出文件夹"),
        "Clear" => Some("清空"),
        "Copy" => Some("复制"),
        "Rename" => Some("重命名"),
        "This folder is empty" => Some("此文件夹为空"),
        "Details" => Some("详情"),
        "Delete selected item?" => Some("删除所选项目？"),
        "This permanently deletes the selected file(s) from this profile and cannot be undone." => Some("这会从此配置档案中永久删除所选文件，且无法撤销。"),
        "Confirm Delete" => Some("确认删除"),
        "Rename File or Folder" => Some("重命名文件或文件夹"),
        "NEW NAME" => Some("新名称"),
        "Enter new filename" => Some("输入新文件名"),
        "Save Name" => Some("保存名称"),
        "Create New Folder" => Some("新建文件夹"),
        "FOLDER NAME" => Some("文件夹名称"),
        "Enter folder name" => Some("输入文件夹名称"),
        "Create Folder" => Some("创建文件夹"),
        "Done" => Some("完成"),
        "Close" => Some("关闭"),
        "Horizon Android Update" => Some("Horizon 安卓更新"),
        "What's New in this release:" => Some("本次更新内容："),
        "Download complete. Ready to install." => Some("下载完成，可以安装。"),
        "Later" => Some("稍后"),
        "Downloading..." => Some("正在下载…"),
        "Install Now" => Some("立即安装"),
        "Latest" => Some("最新"),
        "Installed (Tap to Disable)" => Some("已安装（点击禁用）"),
        "Syncing Modrinth details..." => Some("正在同步 Modrinth 详情…"),
        "About Project" => Some("关于项目"),
        "Screenshots" => Some("截图"),
        "Available Versions" => Some("可用版本"),
        "Open Reports" => Some("打开报告"),
        "Export ZIP" => Some("导出 ZIP"),
        "Settings" => Some("设置"),
        "Video Settings" => Some("视频设置"),
        "Rendering, resolution and performance" => Some("渲染、分辨率与性能"),
        "Launcher Settings" => Some("启动器设置"),
        "Controls" => Some("控制"),
        "HUD touch layout, buttons, sensitivity and profiles" => Some("HUD 触控布局、按钮、灵敏度与配置方案"),
        "Experimental Stuff" => Some("实验性内容"),
        "Unstable features. We put the weird shit here." => Some("不稳定功能。这里放些奇奇怪怪的东西。"),
        "Diagnostics" => Some("诊断"),
        "Logs, device info and troubleshooting" => Some("日志、设备信息与故障排查"),
        "Account" => Some("账户"),
        "Microsoft and Xbox sign-in" => Some("微软与 Xbox 登录"),
        "Hardware GPU driver pipeline used when launching Minecraft" => Some("启动 Minecraft 时使用的硬件 GPU 驱动管线"),
        "Client resolution scale" => Some("客户端分辨率缩放"),
        "Display refresh rate" => Some("屏幕刷新率"),
        "Display aspect ratio" => Some("屏幕宽高比"),
        "Native fullscreen, 16:9 widescreen, 4:3 classic or square" => Some("原生全屏、16:9 宽屏、4:3 经典或方形"),
        "Screen orientation" => Some("屏幕方向"),
        "Sensor landscape, locked landscape or portrait layout" => Some("传感器横屏、锁定横屏或竖屏布局"),
        "Immersive fullscreen" => Some("沉浸式全屏"),
        "Hide Android system navigation bars during launcher and gameplay" => Some("启动器与游戏过程中隐藏安卓系统导航栏"),
        "Inset HUD away from punch-hole cameras and curved display edges" => Some("让 HUD 避开挖孔摄像头与曲面屏边缘"),
        "Minecraft Video" => Some("Minecraft 视频"),
        "Render Distance" => Some("渲染距离"),
        "Simulation Distance" => Some("模拟距离"),
        "Active entity and block-tick radius around the player" => Some("玩家周围活动实体与方块刻的半径"),
        "Field of View (FOV)" => Some("视野（FOV）"),
        "Horizontal camera view angle in degrees" => Some("摄像机水平视角，单位为度"),
        "Graphics Quality Preset" => Some("画质预设"),
        "Cycle between Fast, Fancy and Fabulous rendering modes" => Some("在流畅、精细与极佳渲染模式之间循环切换"),
        "Max Framerate Ceiling" => Some("帧率上限"),
        "Cap gameplay FPS to save power or unlock for high-refresh displays" => Some("限制游戏帧率以省电，或为高刷屏解除限制"),
        "Tap switch to toggle VSync, or cycle Clouds in in-game video options" => Some("点按开关可切换垂直同步，或在游戏内视频选项里循环切换云"),
        "Menu Background Blur" => Some("菜单背景模糊"),
        "Cached zero-lag backdrop blur when opening inventory or pause menus" => Some("打开背包或暂停菜单时的缓存式零延迟背景模糊"),
        "Disable In-Game Animations" => Some("禁用游戏内动画"),
        "Auto (Big.LITTLE Safe)" => Some("自动（大小核安全）"),
        "Default (80 MiB)" => Some("默认（80 MiB）"),
        "Theme" => Some("主题"),
        "Launcher UI scale (Phone DPI)" => Some("启动器界面缩放（手机 DPI）"),
        "Adapts launcher cards, text and buttons to your screen DPI" => Some("让启动器卡片、文字和按钮适配你的屏幕 DPI"),
        "Disable Launcher Animations" => Some("禁用启动器动画"),
        "Active game profile" => Some("当前游戏配置档案"),
        "Each profile isolates its own worlds, mods and options" => Some("每个配置档案独立保存各自的世界、模组与选项"),
        "Input host mode" => Some("输入宿主模式"),
        "Chunk worker thread ceiling" => Some("区块工作线程上限"),
        "Background worldgen and chunk meshing worker limit" => Some("后台世界生成与区块建网的线程上限"),
        "Reusable RAM cache budget" => Some("可复用内存缓存预算"),
        "Quick-join server address" => Some("快速加入的服务器地址"),
        "Optional server IP:port to connect immediately on Play" => Some("可选：点“游玩”时立即连接的服务器 IP:端口"),
        "SERVER IP" => Some("服务器 IP"),
        "Manage saves, resource packs and mods in Android Files" => Some("在安卓文件管理里管理存档、资源包与模组"),
        "Open Files" => Some("打开文件"),
        "LIVE" => Some("实时"),
        "Light" => Some("浅色"),
        "Dark" => Some("深色"),
        "Reset Default" => Some("恢复默认"),
        "Solid BG" => Some("纯色背景"),
        "Gradient BG" => Some("渐变背景"),
        "Horizon BG" => Some("Horizon 背景"),
        "Nightly BG" => Some("夜行背景"),
        "Custom GIF" => Some("自定义 GIF"),
        "PRESET THEMES" => Some("预设主题"),
        "CUSTOM ACCENT COLOR" => Some("自定义强调色"),
        "ACCENT HEX" => Some("强调色 HEX"),
        "BG HEX" => Some("背景 HEX"),
        "CARD HEX" => Some("卡片 HEX"),
        "Stop 1" => Some("起点 1"),
        "Mid Stop" => Some("中间色标"),
        "Mid (Off)" => Some("中间（关闭）"),
        "End Stop" => Some("终点色标"),
        "Typing Name..." => Some("正在输入名称…"),
        "Typing Desc..." => Some("正在输入描述…"),
        "Copy Preset" => Some("复制预设"),
        "Protected" => Some("已保护"),
        "Edit (Pencil)" => Some("编辑（铅笔）"),
        "Customize Controls" => Some("自定义控制"),
        "Import Controls from File Manager" => Some("从文件管理导入控制"),
        "Import Controls" => Some("导入控制"),
        "Export Active Control Preset" => Some("导出当前控制预设"),
        "Export Controls" => Some("导出控制"),
        "PRESET NAME" => Some("预设名称"),
        "Enter preset name" => Some("输入预设名称"),
        "DESCRIPTION" => Some("描述"),
        "Enter preset description" => Some("输入预设描述"),
        "CAMERA" => Some("视角"),
        "Sensitivity (Touch Look Speed)" => Some("灵敏度（触控转视角速度）"),
        "Base in-game 3D look sensitivity stored in options.txt" => Some("保存在 options.txt 中的游戏内 3D 视角灵敏度基准值"),
        "Invert Y-Axis" => Some("反转 Y 轴"),
        "Inverts vertical camera look direction for touch and mouse" => Some("反转触控与鼠标的垂直视角方向"),
        "ERGONOMICS" => Some("手感与布局"),
        "HUD Button Scale" => Some("HUD 按钮缩放"),
        "Global size multiplier for on-screen touch buttons" => Some("屏幕触控按钮的全局大小倍率"),
        "Movement Control Scheme" => Some("移动控制方案"),
        "Switch between classic D-Pad buttons and analog thumb joystick" => Some("在经典方向键与模拟摇杆之间切换"),
        "Joystick Active Touch Zone" => Some("摇杆有效触控区"),
        "Left-Handed HUD Mirroring" => Some("左手模式 HUD 镜像"),
        "Mirrors movement controls to the right side of the screen" => Some("将移动控制镜像到屏幕右侧"),
        "Toggle Sprint Mode" => Some("冲刺开关模式"),
        "Latch sprint on a single tap instead of holding the sprint button" => Some("单击即可锁定冲刺，无需长按冲刺键"),
        "Inventory Walk Controls" => Some("背包内可行走控制"),
        "Keep movement controls active while inventory or chest screens are open" => Some("打开背包或箱子界面时保持移动控制可用"),
        "Auto-Jump" => Some("自动跳跃"),
        "Automatically jump when walking up 1-block terrain steps" => Some("走上 1 格高的地形台阶时自动跳跃"),
        "Haptic Touch Vibration" => Some("触感振动"),
        "Tactile vibration feedback when pressing HUD buttons and breaking blocks" => Some("按下 HUD 按钮和破坏方块时的振动反馈"),
        "Virtual Cursor Scale" => Some("虚拟光标缩放"),
        "Adjust size of the Windows 11 virtual mouse arrow in menus" => Some("调整菜单中 Windows 11 虚拟鼠标箭头的大小"),
        "Gyroscope Aiming" => Some("陀螺仪瞄准"),
        "Tilt your phone for fine bow and crosshair aiming adjustments" => Some("倾斜手机以微调弓箭与准星瞄准"),
        "Gyroscope Sensitivity" => Some("陀螺仪灵敏度"),
        "Fine-tune motion tilt speed when Gyroscope Aiming is enabled" => Some("启用陀螺仪瞄准时微调体感倾斜速度"),
        "MCPE (Default)" => Some("MCPE（默认）"),
        "CLASSIC HUD" => Some("经典 HUD"),
        "PRO OVERLAY" => Some("专业叠加层"),
        "Open Editor" => Some("打开编辑器"),
        "Import JSON" => Some("导入 JSON"),
        "Export Save" => Some("导出存档"),
        "Super Perf Active" => Some("超级性能已启用"),
        "Battery Saver Active" => Some("省电模式已启用"),
        "Balanced Default" => Some("均衡（默认）"),
        "Super Performance Mode" => Some("超级性能模式"),
        "Battery Performance Mode" => Some("省电性能模式"),
        "Max FPS Mode (Uncapped 260 FPS)" => Some("最高帧率模式（不限帧 260 FPS）"),
        "Engine Tuning" => Some("引擎调优"),
        "Zero-Latency Touch Pipeline" => Some("零延迟触控管线"),
        "Fast Chunk Mesh Upload Boost" => Some("快速区块网格上传增强"),
        "Android ADPF Performance Hints" => Some("安卓 ADPF 性能提示"),
        "Detailed GPU Pass Profiling" => Some("GPU 渲染阶段详细分析"),
        "Crash Log Recorded" => Some("已记录崩溃日志"),
        "Runtime Healthy" => Some("运行状态正常"),
        "View Summary" => Some("查看摘要"),
        "Export JSONL" => Some("导出 JSONL"),
        "World Files" => Some("世界文件"),
        "New Folder" => Some("新建文件夹"),
        "Horizon Built-in" => Some("Horizon 内置"),
        "Checking for updates..." => Some("正在检查更新…"),
        "No additional description available." => Some("暂无更多描述。"),
        "GIF is larger than 40 MB" => Some("GIF 超过 40 MB"),
        "GIF has no frames" => Some("GIF 没有帧"),
        "Open system File Manager to choose where to save your exported control .json" => Some("打开系统文件管理，选择导出控制 .json 的保存位置"),
        "Duplicate selected layout into a new independent preset (asks to replace if same name)" => Some("把所选布局复制为新的独立预设（同名时会询问是否替换）"),
        "Direct finger drag camera rotation speed multiplier" => Some("手指直接拖动时视角旋转速度的倍率"),
        "Separates aiming and camera look with center crosshair" => Some("以中心准星分隔瞄准与视角转动"),
        "Choose Follow Finger, Mid-Bottom Left, Right Side, or Fixed origin" => Some("选择跟随手指、左下中部、右侧或固定原点"),
        "Windows 11 menu cursor scaling and motion-assisted gyroscope aiming" => Some("Windows 11 菜单光标缩放与体感辅助陀螺仪瞄准"),
        "Authoritative Virtual Mouse" => Some("权威虚拟鼠标"),
        "Enable virtual mouse pointer in menus and on-demand in GoyControl" => Some("在菜单中启用虚拟鼠标指针，并可在 GoyControl 中按需启用"),
        "Caps framerate to 60 FPS with VSync and reduces background worker wakeups" => Some("帧率限制为 60 FPS 并开启垂直同步，同时减少后台线程唤醒"),
        "Disables VSync, unlocks framerate ceiling and requests maximum display Hz" => Some("关闭垂直同步，解除帧率上限并请求屏幕最高刷新率"),
        "Increases per-frame GPU upload budget to 4 MiB to eliminate movement stutter" => Some("将每帧 GPU 上传额度提升到 4 MiB，消除移动卡顿"),
        "Records per-pass GPU timings in diagnostic reports (adds minor overhead)" => Some("在诊断报告中记录每个渲染阶段的 GPU 耗时（会有少量额外开销）"),
        "Packages logs and device info into a local ZIP for troubleshooting" => Some("将日志与设备信息打包为本地 ZIP，便于排查问题"),
        "JSONL frame-time recorder and direct access to profile world saves" => Some("JSONL 帧耗时记录器，以及配置档案存档的直达入口"),
        "Record gameplay performance" => Some("记录游戏性能"),
        "Captures frame-time and chunk-build telemetry during Play (up to 30 min)" => Some("游玩时采集帧耗时与区块构建遥测（最长 30 分钟）"),
        "Export raw performance data (.jsonl)" => Some("导出原始性能数据（.jsonl）"),
        "Share or inspect recorded frame telemetry in Android Files" => Some("在安卓文件管理中分享或查看记录的帧遥测数据"),
        "Open worlds folder in system Files to back up or copy saves" => Some("在系统文件管理中打开世界文件夹，以备份或复制存档"),
        "Game preparation cancelled." => Some("游戏准备已取消。"),
        "Super Performance Mode disabled." => Some("超级性能模式已关闭。"),
        "Battery Performance Mode enabled: 60 FPS cap with VSync and balanced workers." => Some("省电性能模式已开启：帧率限制 60 FPS，开启垂直同步并使用均衡线程。"),
        "Battery Performance Mode disabled." => Some("省电性能模式已关闭。"),
        "Max FPS Mode enabled: 260 FPS uncapped with VSync disabled and high-refresh requested." => Some("最高帧率模式已开启：不限帧 260 FPS，关闭垂直同步并请求高刷新率。"),
        "Max FPS Mode disabled (balanced 120 FPS default restored)." => Some("最高帧率模式已关闭（已恢复 120 FPS 均衡默认）。"),
        "Zero-Latency Touch Pipeline active: zero deadzone on look and virtual mouse." => Some("零延迟触控管线已启用：视角与虚拟鼠标零死区。"),
        "Standard touch pipeline active." => Some("标准触控管线已启用。"),
        "Fast Chunk Mesh Upload Boost active." => Some("快速区块网格上传增强已启用。"),
        "Standard chunk mesh upload active." => Some("标准区块网格上传已启用。"),
        "Cancelled replacing existing control preset." => Some("已取消替换现有控制预设。"),
        "Game files opened. Worlds, mods, packs, shaders and reports are available here." => Some("已打开游戏文件。世界、模组、资源包、光影与报告都在这里。"),
        "ADPF gives Android CPU frame-work hints on supported devices. It does not cap FPS or guarantee a speedup." => Some("ADPF 会在支持的设备上向安卓提供 CPU 帧调度提示。它不限制帧率，也不保证提速。"),
        "Detailed GPU profiling records diagnostics and has overhead. Reports remain on this device." => Some("GPU 详细分析会记录诊断信息并有额外开销。报告仅保存在本机。"),
        "Repository opened in browser." => Some("已在浏览器中打开仓库。"),
        "No browser available to open the repository." => Some("没有可用的浏览器来打开仓库。"),
        "Discord opened in browser." => Some("已在浏览器中打开 Discord。"),
        "No browser available to open Discord." => Some("没有可用的浏览器来打开 Discord。"),
        "Opened Reports folder in system Files." => Some("已在系统文件管理中打开报告文件夹。"),
        "Launcher animations enabled." => Some("启动器动画已启用。"),
        "In-game animations enabled." => Some("游戏内动画已启用。"),
        "Recording starts on Play. Detailed timings add overhead. Return here to save the report." => Some("点“游玩”时开始记录。详细计时会带来额外开销。回到此处可保存报告。"),
        "Performance recording off." => Some("性能记录已关闭。"),
        "Reports opened in Files. Copy or share a report from there." => Some("已在文件管理中打开报告。可在那里复制或分享报告。"),
        "Choose a GIF for your custom background (photos are ignored)." => Some("为自定义背景选择一个 GIF（图片会被忽略）。"),
        "Theme reset to Horizon default (Obsidian Violet)." => Some("主题已恢复为 Horizon 默认（曜石紫）。"),
        "Built-in profile root folders cannot be renamed." => Some("内置配置档案的根文件夹无法重命名。"),
        "Select a single file or folder to rename." => Some("请选择单个文件或文件夹进行重命名。"),
        "Built-in profile root folders cannot be deleted." => Some("内置配置档案的根文件夹无法删除。"),
        "Select one or more items to delete." => Some("请选择一项或多项进行删除。"),
        "Select a file or folder (or tap Export on any row) to export." => Some("请选择文件或文件夹（或点按任意一行的“导出”）进行导出。"),
        "Signing in..." => Some("正在登录…"),
        "Offline / Sign in" => Some("离线 / 登录"),
        "Register our Microsoft public client application first, then enter its client ID." => Some("请先注册我们的 Microsoft 公共客户端应用，再填入其客户端 ID。"),
        "Signed out. Offline play is available." => Some("已退出登录。可离线游玩。"),
        "Code copied. Paste it on the Microsoft page." => Some("代码已复制。请粘贴到 Microsoft 页面。"),
        "Could not copy the code. Try again." => Some("无法复制代码，请重试。"),
        "Accounts" => Some("账户"),
        "Choose how you want to play" => Some("选择你的游玩方式"),
        "Choose an account or play offline" => Some("选择一个账户，或离线游玩"),
        "Your accounts" => Some("你的账户"),
        "Ely.by account" => Some("Ely.by 账户"),
        "Credentials go only to authserver.ely.by" => Some("凭据只会发送到 authserver.ely.by"),
        "Offline profile" => Some("离线档案"),
        "A local name for single-player and LAN" => Some("用于单人和局域网游戏的本地名称"),
        "Xbox and Minecraft profile" => Some("Xbox 与 Minecraft 档案"),
        "Microsoft account" => Some("Microsoft 账户"),
        "Xbox and Minecraft" => Some("Xbox 与 Minecraft"),
        "Alternative auth" => Some("其他登录方式"),
        "Offline" => Some("离线"),
        "Play without signing in" => Some("不登录也可游玩"),
        "Saved accounts" => Some("已保存的账户"),
        "Switch account" => Some("切换账户"),
        "Offline player" => Some("离线玩家"),
        "Add account" => Some("添加账户"),
        "Username or email" => Some("用户名或邮箱"),
        "Password" => Some("密码"),
        "Two-factor code" => Some("两步验证码"),
        "Optional" => Some("可选"),
        "Done editing" => Some("编辑完成"),
        "Sign in to Ely.by" => Some("登录 Ely.by"),
        "Back to accounts" => Some("返回账户列表"),
        "Player name" => Some("玩家名称"),
        "Enter a name" => Some("输入名称"),
        "Use offline account" => Some("使用离线账户"),
        "SIGN-IN CODE" => Some("登录代码"),
        "Copy code" => Some("复制代码"),
        "Open browser" => Some("打开浏览器"),
        "Your account is saved on this device. Sessions renew automatically." => Some("你的账户已保存在本设备上。会话会自动续期。"),
        "Requesting a sign-in code..." => Some("正在请求登录代码…"),
        "Request Minecraft API approval" => Some("申请 Minecraft API 授权"),
        "Copy code and open browser" => Some("复制代码并打开浏览器"),
        "Restart browser sign-in" => Some("重新进行浏览器登录"),
        "Switch Microsoft account" => Some("切换 Microsoft 账户"),
        "Sign in with browser" => Some("用浏览器登录"),
        "Device code" => Some("设备代码"),
        "Sign out" => Some("退出登录"),
        "Back" => Some("返回"),
        "Aspect ratio" => Some("宽高比"),
        "Fits the entire picture without stretching. Touch coordinates follow the picture. Portrait swaps width and height." => Some("完整显示画面且不拉伸，触控坐标跟随画面。竖屏时宽高互换。"),
        "Reusable RAM cache" => Some("可复用内存缓存"),
        "Engine default (80 MiB)" => Some("引擎默认（80 MiB）"),
        "Chunk worker limit" => Some("区块工作线程上限"),
        "Ceiling for generation and meshing workers, not all app threads. Lower values can reduce CPU contention but slow loading. Applies on next Play." => Some("世界生成与建网线程的上限，不包含其他应用线程。较低的值可减少 CPU 争用但会拖慢加载。下次游玩时生效。"),
        "No additional limit" => Some("无额外限制"),
        "An Android display preference, not a game FPS cap. Unsupported rates may be ignored." => Some("这是安卓显示偏好，不是游戏帧率上限。不受支持的刷新率可能被忽略。"),
        "System default" => Some("系统默认"),
        "Native resolution" => Some("原生分辨率"),
        "Lower resolution for the whole picture" => Some("降低整个画面的分辨率"),
        "Custom percentage..." => Some("自定义百分比…"),
        "Enter a value from 25 to 100" => Some("请输入 25 到 100 之间的值"),
        "Client resolution" => Some("客户端分辨率"),
        "Small screens retain a usable menu size." => Some("小屏幕也能保持可用的菜单尺寸。"),
        "Input mode" => Some("输入模式"),
        "Mouse mode uses a physical keyboard. Touch mode keeps the Android keyboard." => Some("鼠标模式使用物理键盘；触控模式保留安卓键盘。"),
        "Applies to the launcher and game. Does not change touch bindings." => Some("影响启动器与游戏，不会改变触控绑定。"),
        "Rendering mode" => Some("渲染模式"),
        "Uses the system GPU driver. Applies on the next game launch." => Some("使用系统 GPU 驱动。下次启动游戏时生效。"),
        "Optimized Vulkan pipeline with per-page draw batching and high-throughput chunk streaming." => Some("优化后的 Vulkan 管线，具备分页绘制批处理与高吞吐区块流式加载。"),
        "Standard Vulkan rendering path with direct per-section draws." => Some("标准 Vulkan 渲染路径，逐区段直接绘制。"),
        "Default profile" => Some("默认档案"),
        "Separate saves, mods and packs" => Some("独立的存档、模组与资源包"),
        "Create profile" => Some("创建档案"),
        "Choose profile" => Some("选择档案"),
        "Each profile keeps its own game settings and saves." => Some("每个档案都会保存各自的游戏设置与存档。"),
        "Launcher UI scale" => Some("启动器界面缩放"),
        "Adapts the launcher to your phone's DPI. Increase or decrease if touch controls and text feel too small or too large." => Some("让启动器适配你手机的 DPI。若触控与文字偏小或偏大，可在此调高或调低。"),
        "Automatically matches your display's DPI density" => Some("自动匹配你屏幕的 DPI 密度"),
        "Fits more rows on screen" => Some("屏幕上能容纳更多行"),
        "Standard phone DPI scaling" => Some("标准手机 DPI 缩放"),
        "Larger buttons, cards and text" => Some("更大的按钮、卡片与文字"),
        "Maximum touch comfort on high-DPI phones" => Some("在高 DPI 手机上获得最佳触控舒适度"),
        "MCPE Control Presets" => Some("MCPE 控制预设"),
        "GoyControl Control Presets" => Some("GoyControl 控制预设"),
        "Independent MCPE presets stored in controls/mcpe/. Default is protected." => Some("独立存放于 controls/mcpe/ 的 MCPE 预设，默认预设受保护。"),
        "Independent GoyControl presets stored in controls/goycontrol/. Default is protected." => Some("独立存放于 controls/goycontrol/ 的 GoyControl 预设，默认预设受保护。"),
        "Remove add-on?" => Some("移除附加内容？"),
        "Deletes only the selected file from this profile. This cannot be undone." => Some("仅从此档案删除所选文件，且无法撤销。"),
        "Remove" => Some("移除"),
        "Calculating..." => Some("正在计算…"),
        "Paused" => Some("已暂停"),
        "ETA --" => Some("剩余时间 --"),
        "All" => Some("全部"),
        "Skins" => Some("皮肤"),
        "Theme Customization" => Some("主题自定义"),
        "Controls & HUD Layout" => Some("控制与 HUD 布局"),
        "Diagnostics & Logs" => Some("诊断与日志"),
        "Select one or more files or folders first." => Some("请先选择一个或多个文件或文件夹。"),
        "Cut" => Some("剪切"),
        "Copied" => Some("已复制"),
        "Clipboard is empty." => Some("剪贴板为空。"),
        "Moved" => Some("已移动"),
        "Pasted" => Some("已粘贴"),
        "Download cancelled." => Some("下载已取消。"),
        "Retry" => Some("重试"),
        "Launcher worker stopped" => Some("启动器工作线程已停止"),
        "Search worker stopped" => Some("搜索工作线程已停止"),
        "Press Import .hmod to download this HTTPS link" => Some("点“导入 .hmod”以下载此 HTTPS 链接"),
        "Searching... You can switch tabs while results load." => Some("正在搜索… 加载结果时可切换标签页。"),
        "No Horizon shader packs match this search. Try another query or import a .hshader." => Some("没有匹配此搜索的 Horizon 光影包。换个关键词，或导入 .hshader。"),
        "Custom .hmod Package" => Some("自定义 .hmod 包"),
        "Downloading sandboxed .hmod over HTTPS..." => Some("正在通过 HTTPS 下载沙箱中的 .hmod…"),
        "Horizon mod exceeds 32 MiB" => Some("Horizon 模组超过 32 MiB"),
        "Downloading shader pack ZIP..." => Some("正在下载光影包 ZIP…"),
        "Installing Horizon Native Shader (.hshader)..." => Some("正在安装 Horizon 原生光影（.hshader）…"),
        "Installing Horizon mod package..." => Some("正在安装 Horizon 模组包…"),
        "Checking compatibility and downloading..." => Some("正在检查兼容性并下载…"),
        "Unsupported download source" => Some("不支持的下载来源"),
        "Verified" => Some("已校验"),
        "Mod updated and ready in-game" => Some("模组已更新，可在游戏中使用"),
        "Selection saved for the next game launch" => Some("已保存选择，下次启动游戏时生效"),
        "Refusing a redirected content path" => Some("已拒绝被重定向的内容路径"),
        "Invalid content filename" => Some("内容文件名无效"),
        "Refusing a redirected content directory" => Some("已拒绝被重定向的内容目录"),
        "Only an explicitly selected regular add-on file can be removed" => Some("只能移除明确选择的常规附加文件"),
        "Permissions: none required (sandboxed native hooks)" => Some("权限：无需任何权限（沙箱原生钩子）"),
        "Enter a Modrinth mod name/slug or pick a local .jar / .mrpack file first." => Some("请先输入 Modrinth 模组名/slug，或选择本地 .jar / .mrpack 文件。"),
        "Running native horizon-port-pack compiler..." => Some("正在运行原生 horizon-port-pack 编译器…"),
        "Searching Modrinth for Java .jar / .mrpack..." => Some("正在 Modrinth 搜索 Java .jar / .mrpack…"),
        "Native Hook Bundle (.hnmod) active in profile." => Some("配置档案中已启用原生钩子包（.hnmod）。"),
        "Custom theme color applied and saved." => Some("自定义主题颜色已应用并保存。"),
        "Step 2/2: Edit preset description and press Enter to save." => Some("第 2/2 步：编辑预设描述，按回车保存。"),
        "Cloud profile synchronized. Local overrides are kept separate." => Some("云端档案已同步。本地覆盖项独立保留。"),
        "Applied locally. The account's cloud profile is unchanged." => Some("已在本地应用。账户的云端档案保持不变。"),
        "Choose a PNG image in Android Files." => Some("在安卓文件管理中选择一张 PNG 图片。"),
        "Using the account's cloud appearance. No cloud changes were made." => Some("正在使用账户的云端外观，未修改云端数据。"),
        "Local override cleared. Using the default appearance." => Some("已清除本地覆盖，正在使用默认外观。"),
        "Offline appearance is local to this installation." => Some("离线外观仅保存在本次安装中。"),
        "Ely.by cloud skins are managed at ely.by. Custom capes can be applied locally." => Some("Ely.by 云端皮肤需在 ely.by 网站管理，自定义披风可在本地应用。"),
        "Select a local skin before uploading to your Microsoft profile." => Some("请先选择本地皮肤，再上传到你的 Microsoft 档案。"),
        "Contacting account service..." => Some("正在联系账户服务…"),
        "Sign in before synchronizing your cloud appearance." => Some("请先登录，再同步云端外观。"),
        "The selected account changed. Open the gallery again." => Some("所选账户已变更，请重新打开图库。"),
        "Select a skin first." => Some("请先选择皮肤。"),
        "Skins & Capes Studio" => Some("皮肤与披风工坊"),
        "Preview 3D capes, manage local cape overrides, or activate cloud account capes." => Some("预览 3D 披风、管理本地披风覆盖，或启用云端账户披风。"),
        "Inspect your 3D character model, switch arm styles, and manage local or cloud skins." => Some("查看你的 3D 角色模型、切换手臂样式，并管理本地或云端皮肤。"),
        "Cape Hidden" => Some("披风已隐藏"),
        "Slim (3px Arms)" => Some("纤细（3 像素手臂）"),
        "Classic (4px Arms)" => Some("经典（4 像素手臂）"),
        "Cape Visibility: Hidden (Tap to Show)" => Some("披风可见性：隐藏（点击显示）"),
        "Cape Visibility: Shown (Tap to Hide)" => Some("披风可见性：显示（点击隐藏）"),
        "Arm Model: Alex / Slim (3px)" => Some("手臂模型：Alex / 纤细（3 像素）"),
        "Arm Model: Steve / Classic (4px)" => Some("手臂模型：Steve / 经典（4 像素）"),
        "Active Local Override" => Some("当前本地覆盖"),
        "Cape Hidden Locally" => Some("披风已在本地隐藏"),
        "Account Cloud Cape" => Some("账户云端披风"),
        "No Cape Equipped" => Some("未装备披风"),
        "Default Appearance (Steve / Classic)" => Some("默认外观（Steve / 经典）"),
        "Synchronizing with account service..." => Some("正在与账户服务同步…"),
        "Waiting for Android file picker..." => Some("正在等待安卓文件选择器…"),
        "Apply" => Some("应用"),
        "No custom capes in your gallery yet" => Some("图库中还没有自定义披风"),
        "No custom skins in your gallery yet" => Some("图库中还没有自定义皮肤"),
        "Clear Local Cape Override" => Some("清除本地披风覆盖"),
        "Reset to Default Appearance Locally" => Some("在本地恢复默认外观"),
        "Use Cloud Appearance" => Some("使用云端外观"),
        "Syncing Cloud..." => Some("正在同步云端…"),
        "Refresh Cloud Profile" => Some("刷新云端档案"),
        "Upload Selected Skin to Microsoft Profile" => Some("将所选皮肤上传到 Microsoft 档案"),
        "Manage Ely.by Cloud Skin on Website" => Some("在网站上管理 Ely.by 云端皮肤"),
        "Screenshot gallery" => Some("截图图库"),
        "Performance report" => Some("性能报告"),
        "Screenshot" => Some("截图"),
        "Android could not open file export" => Some("安卓无法打开文件导出"),
        "Invalid screenshot name" => Some("截图名称无效"),
        "Launching Minecraft 26.3..." => Some("正在启动 Minecraft 26.3…"),
        "Preparing account session and appearance..." => Some("正在准备账户会话与外观…"),
        "This APK is missing its engine data. Install a complete build." => Some("此 APK 缺少引擎数据，请安装完整版本。"),
        "The selected account changed. Choose Play again." => Some("所选账户已变更，请重新点“游玩”。"),
        "Dns Failed" => Some("DNS 解析失败"),
        "lookup address" => Some("解析地址"),
        "Minecraft download interrupted: DNS could not resolve the download host. Check your connection, VPN or Private DNS, then retry Download. Completed files are kept." => Some("Minecraft 下载中断：DNS 无法解析下载主机。请检查网络、VPN 或私人 DNS 后重试下载。已完成的文件会保留。"),
        "New release with improvements and fixes." => Some("新版本带来改进与修复。"),
        "No APK asset found in release." => Some("该发行版中没有 APK 资源。"),
        "Local diagnostics" => Some("本地诊断"),
        "Export one diagnostic ZIP to send with your report. It includes local logs, Android exit history and retained performance recordings. Review before sharing." => Some("导出一个诊断 ZIP 以便随报告发送。它包含本地日志、安卓退出记录与保留的性能录制。分享前请先查看内容。"),
        "binary system trace: original retained privately on device" => Some("二进制系统跟踪：原始文件仅保留在本机"),
        "Expected a Modrinth shader pack" => Some("需要 Modrinth 光影包"),
        "No downloadable shader ZIP is available" => Some("没有可下载的光影 ZIP"),
        "This shader requires additional projects which Horizon cannot install automatically" => Some("此光影需要额外项目，Horizon 无法自动安装"),
        "Shader file is missing" => Some("光影文件缺失"),
        "Shader ZIP exceeds 256 MiB" => Some("光影 ZIP 超过 256 MiB"),
        "Unsafe shader file name" => Some("光影文件名不安全"),
        "Shader folder cannot be a symbolic link" => Some("光影文件夹不能是符号链接"),
        "Cannot replace a folder or symbolic link" => Some("无法替换文件夹或符号链接"),
        "This shader file already exists. Remove it in Installed or rename it in Files first" => Some("此光影文件已存在。请先在“已安装”中移除，或在文件管理中重命名。"),
        "This ZIP is a native Horizon shader pack. Use Import file to install it as .hshader" => Some("此 ZIP 是 Horizon 原生光影包，请用“导入文件”以 .hshader 安装。"),
        "The source supplies no checksum" => Some("来源未提供校验值"),
        "Experimental shader compatibility" => Some("实验性光影兼容"),
        "Verified Horizon Shader (.hshader)" => Some("已校验的 Horizon 光影（.hshader）"),
        // ---- navigation / pages ----
        "Play" => Some("游玩"),
        "Compiler" => Some("编译器"),
        "Resource Pack" => Some("资源包"),
        "Packs" => Some("资源包"),
        "Shaders" => Some("光影"),
        "← Back" => Some("← 返回"),
        // ---- settings overview cards ----
        "Theme customization, profiles, DPI scale & preferences" => {
            Some("主题自定义、配置档案、DPI 缩放与偏好")
        }
        // ---- wardrobe (skins / capes) ----
        "+ Import Skin PNG" => Some("+ 导入皮肤 PNG"),
        "+ Import Cape PNG" => Some("+ 导入披风 PNG"),
        "Import a 64×64 PNG skin or select below" => Some("导入 64×64 PNG 皮肤，或在下方选择"),
        "Import a 64×32 PNG cape or select below" => Some("导入 64×32 PNG 披风，或在下方选择"),
        "Tap '+ Import Skin PNG' above to add a 64×64 skin texture from your device." => {
            Some("点按上方“+ 导入皮肤 PNG”，从设备添加 64×64 皮肤贴图。")
        }
        "Tap '+ Import Cape PNG' above to add a 64×32 cape texture from your device." => {
            Some("点按上方“+ 导入披风 PNG”，从设备添加 64×32 披风贴图。")
        }
        "Cloud Cape · Tap to activate" => Some("云端披风 · 点按启用"),
        "Local Cape PNG · Tap to equip" => Some("本地披风 PNG · 点按装备"),
        "Local Skin PNG · Tap to equip" => Some("本地皮肤 PNG · 点按装备"),
        "Local Gallery · Currently applied" => Some("本地图库 · 当前已应用"),
        "3D Cape View" => Some("3D 披风预览"),
        "Active" => Some("使用中"),
        // ---- Play bento card ----
        "Official Horizon Mods • In-Process Engine" => Some("官方 Horizon 模组 • 进程内引擎"),
        "RELEASE HIGHLIGHTS — MINECRAFT 26.3 • HORIZON ANDROID" => {
            Some("版本亮点 — MINECRAFT 26.3 • HORIZON 安卓版")
        }
        "• Downloads official Minecraft 26.3 assets directly from Mojang with 6-step verification" => {
            Some("• 直接从 Mojang 下载官方 Minecraft 26.3 资源，经过 6 步校验")
        }
        "• Hardware Vulkan GPU batching, Vulkan compatibility & experimental OpenGL ES rendering" => {
            Some("• 硬件 Vulkan GPU 批处理、Vulkan 兼容模式与实验性 OpenGL ES 渲染")
        }
        "• Full MCPE & GoyControl touch studio with file manager import/export & Microsoft sign-in" => {
            Some("• 完整 MCPE 与 GoyControl 触控工坊，支持文件管理导入导出与 Microsoft 登录")
        }
        "• Uncapped Max FPS (260 FPS) with Vulkan non-blocking swapchain & 120Hz+ display" => {
            Some("• 不限帧最高 260 FPS，Vulkan 非阻塞交换链，支持 120Hz+ 屏幕")
        }
        "• Native horizon-port-pack compiler (.jar -> .hmod + .hnmod) & Modrinth auto-port" => {
            Some("• 原生 horizon-port-pack 编译器（.jar -> .hmod + .hnmod）与 Modrinth 自动移植")
        }
        "• Google Sans typography, Jetpack Compose Material You UI & GoyControl snap-grid" => {
            Some("• Google Sans 字体、Jetpack Compose Material You 界面与 GoyControl 吸附网格")
        }
        // ---- renderer modes ----
        "Vulkan / GPU batching" => Some("Vulkan / GPU 批处理"),
        "OpenGL ES / experimental" => Some("OpenGL ES / 实验性"),
        "Vulkan / compatibility" => Some("Vulkan / 兼容模式"),
        // ---- mod catalog meta lines ----
        "Horizon Built-in • Tap for versions, Modrinth info & screenshots" => {
            Some("Horizon 内置 • 点按查看版本、Modrinth 信息与截图")
        }
        "Built-in • Tap for info" => Some("内置 · 点按查看信息"),
        "Hold Z to zoom; configurable in Options > Mods" => {
            Some("按住 Z 缩放；可在 选项 > 模组 中配置")
        }
        "A configurable map in the screen corner" => Some("屏幕角落的可配置小地图"),
        "Item recipes and uses beside the inventory" => Some("在背包旁显示物品配方与用途"),
        "Configurable modules for the F3 debug screen" => Some("F3 调试屏幕的可配置模块"),
        // ---- misc visible labels ----
        "Search installed mods, packs & shaders..." => Some("搜索已安装的模组、资源包与光影…"),
        "Sort: Name" => Some("排序：名称"),
        "Sort: Size" => Some("排序：大小"),
        "Sort: Status" => Some("排序：状态"),
        "Sort: Type" => Some("排序：类型"),
        "ON" => Some("开"),
        "OFF" => Some("关"),
        "On" => Some("开"),
        "Off" => Some("关"),
        "Fast ›" => Some("流畅 ›"),
        "Fancy ›" => Some("精细 ›"),
        "Unlimited ›" => Some("不限 ›"),
        // ---- in-game control hub (touch_ui) ----
        "Horizon Control Hub" => Some("Horizon 控制中心"),
        "Configure touch controls, virtual mouse & feedback" => {
            Some("配置触控控制、虚拟鼠标与反馈")
        }
        "MCPE Controls" => Some("MCPE 控制"),
        "GoyControl HUD" => Some("GoyControl HUD"),
        "Recommended" => Some("推荐"),
        "Aiming" => Some("瞄准"),
        "Buttons" => Some("按钮"),
        "Advanced" => Some("高级"),
        // Recommended tab
        "REAL-TIME 3D RESOLUTION & PERFORMANCE" => Some("实时 3D 分辨率与性能"),
        "Real-Time 3D Resolution Scale (Zero-Lag)" => Some("实时 3D 分辨率缩放（零延迟）"),
        "FAST AIM, VIRTUAL MOUSE & CONTROLS" => Some("快速瞄准、虚拟鼠标与控制"),
        "Touch Look Sensitivity" => Some("触控视角灵敏度"),
        "Virtual Mouse Pointer" => Some("虚拟鼠标指针"),
        "Off by default; enable for desktop pointer in menus & inventory" => {
            Some("默认关闭；在菜单与背包中启用桌面指针")
        }
        "Virtual Mouse Speed" => Some("虚拟鼠标速度"),
        "Switch Control System" => Some("切换控制方案"),
        "Open layout & property studio" => Some("打开布局与属性编辑器"),
        "Send Key (Keyboard / Mouse / Action)" => Some("发送按键（键盘 / 鼠标 / 动作）"),
        "Fast access: open 104-key PC keyboard, mouse buttons, scroll & actions" => {
            Some("快速打开 104 键 PC 键盘、鼠标按键、滚轮与动作")
        }
        "In-Game Animations" => Some("游戏内动画"),
        "Animated block textures, view bobbing, FOV transitions & menu motion" => {
            Some("方块纹理动画、视角摆动、FOV 过渡与菜单动效")
        }
        // Controls tab
        "CONTROL MODE" => Some("控制方案"),
        "Vanilla touch controls" => Some("原版触控控制"),
        "Custom layout & keybinds" => Some("自定义布局与按键绑定"),
        "Open layout editor" => Some("打开布局编辑器"),
        "Control Presets" => Some("控制预设"),
        "POINTER, CAMERA & AIM" => Some("指针、视角与瞄准"),
        "Windows 11 pointer; auto-shows when MCPE controls are hidden" => {
            Some("Windows 11 指针；MCPE 控制隐藏时自动显示")
        }
        "Reverse vertical camera look direction" => Some("反转垂直视角方向"),
        "Split Touch (Aim & Look)" => Some("分离触控（瞄准与视角）"),
        "Use center crosshair instead of tap-anywhere interaction" => {
            Some("使用中心准星，而非任意点按交互")
        }
        // Aiming tab
        "AIMING, VIRTUAL MOUSE & GYROSCOPE" => Some("瞄准、虚拟鼠标与陀螺仪"),
        "D-Pad + Crosshair/Touch" => Some("方向键 + 准星/触控"),
        "Joystick + Crosshair" => Some("摇杆 + 准星"),
        "Joystick + Tap to Interact" => Some("摇杆 + 点按交互"),
        "Movement & Aim Mode" => Some("移动与瞄准模式"),
        "Joystick Active Zone" => Some("摇杆活动区域"),
        "Authoritative toggle for MCPE and GoyControl menus" => {
            Some("MCPE 与 GoyControl 菜单的权威开关")
        }
        "Pointer Size" => Some("指针大小"),
        "Tilt device for fine camera and bow aiming" => Some("倾斜设备以微调视角与弓箭瞄准"),
        "Mid-Bottom Left (Anywhere)" => Some("左下中部（任意位置）"),
        "Right Side (Ignores Buttons)" => Some("右侧（忽略按钮）"),
        "Joystick in Absolute Place" => Some("摇杆固定在原位"),
        "Follow Finger (Floating)" => Some("跟随手指（浮动）"),
        // Buttons tab
        "BUTTON SIZING, HANDEDNESS & BEHAVIOR" => Some("按钮尺寸、左右手与行为"),
        "Global Button Scale" => Some("全局按钮缩放"),
        "Left-Handed Layout" => Some("左手布局"),
        "Mirror movement and action buttons horizontally" => Some("水平镜像移动与动作按钮"),
        "Toggle Sprint" => Some("冲刺开关"),
        "Latch sprint on tap instead of holding" => Some("点按锁定冲刺，无需长按"),
        // Advanced tab
        "FEEDBACK, GAMEPLAY & SHORTCUTS" => Some("反馈、玩法与快捷键"),
        "Haptic Feedback" => Some("触感反馈"),
        "Vibrate on block break, damage and touch button presses" => {
            Some("破坏方块、受伤与按触控按钮时振动")
        }
        "Automatically jump when walking into 1-block ledges" => Some("走上 1 格高台阶时自动跳跃"),
        "Apply Standard Menu Visibility" => Some("应用标准菜单可见性"),
        "Reset in-game vs in-menu visibility flags for active system" => {
            Some("重置当前方案的游戏内/菜单可见性标志")
        }
        "QUICK DESKTOP KEYS & CUSTOM INPUT" => Some("快捷桌面按键与自定义输入"),
        "Send Custom Input (Keyboard / Mouse / Action)" => {
            Some("发送自定义输入（键盘 / 鼠标 / 动作）")
        }
        "Open 104-key PC keyboard, mouse buttons, scroll wheel & actions" => {
            Some("打开 104 键 PC 键盘、鼠标按键、滚轮与动作")
        }
        "Force Kill" => Some("强制结束"),
        "Open Logs" => Some("打开日志"),
        // Joystick / component inspector modal
        "Joystick & Analog Base Inspector" => Some("摇杆与模拟基座检查器"),
        "Customize stick knob, analog base ring, active zone & visibility" => {
            Some("自定义摇杆头、基座圆环、活动区域与可见性")
        }
        "Exclusive Binding (Keyboard OR Mouse) • Icon, style & geometry" => {
            Some("独占绑定（键盘或鼠标）• 图标、样式与几何")
        }
        "Customize visual style, icon badge, geometry, stroke & events" => {
            Some("自定义视觉样式、图标角标、几何、描边与事件")
        }
        "Customize style, icon, opacity, shape, stroke & visibility" => {
            Some("自定义样式、图标、透明度、形状、描边与可见性")
        }
        "Component Properties" => Some("组件属性"),
        "Configure control appearance & behavior" => Some("配置控件外观与行为"),
        "1. Stick & Style" => Some("1. 摇杆与样式"),
        "2. Analog Base" => Some("2. 模拟基座"),
        "3. Zone & Visibility" => Some("3. 区域与可见性"),
        "1. Style & Colors" => Some("1. 样式与颜色"),
        "2. Shape & Stroke" => Some("2. 形状与描边"),
        "3. Events & Behavior" => Some("3. 事件与行为"),
        "STICK KNOB DIMENSIONS & STROKE" => Some("摇杆头尺寸与描边"),
        "● Style: Custom GoyControl Stick  v" => Some("● 样式：自定义 GoyControl 摇杆  v"),
        "● Style: Default MCPE Stick  v" => Some("● 样式：默认 MCPE 摇杆  v"),
        "Stick Size" => Some("摇杆大小"),
        "Stick Alpha" => Some("摇杆透明度"),
        "Stick Stroke" => Some("摇杆描边"),
        "STICK COLOR" => Some("摇杆颜色"),
        "● Cycle Stick Stroke Col" => Some("● 切换摇杆描边颜色"),
        "ANALOG BASE RING GEOMETRY & INPUT MODE" => Some("模拟基座圆环几何与输入模式"),
        "● Mode: D-Pad  v" => Some("● 模式：方向键  v"),
        "● Mode: Analog Stick  v" => Some("● 模式：模拟摇杆  v"),
        "Base Alpha" => Some("基座透明度"),
        "Base Stroke" => Some("基座描边"),
        "Base Round" => Some("基座圆角"),
        "BASE COLOR" => Some("基座颜色"),
        "● Cycle Base Stroke Col" => Some("● 切换基座描边颜色"),
        "ACTIVE TOUCH ZONE & VISIBILITY RULES" => Some("活动触控区域与可见性规则"),
        "Joystick Footprint" => Some("摇杆占比"),
        "In Game" => Some("游戏内"),
        "In Menu" => Some("菜单中"),
        "Preset Vis All" => Some("预设全部可见"),
        "Delete Joystick" => Some("删除摇杆"),
        // Editor toolbar & control names
        "Props" => Some("属性"),
        "Grid: ON" => Some("网格：开"),
        "Grid" => Some("网格"),
        "Add" => Some("添加"),
        "HIDDEN" => Some("已隐藏"),
        "Movement" => Some("移动"),
        "Sprint" => Some("疾跑"),
        "Jump / fly up" => Some("跳跃 / 上升"),
        "Sneak / fly down" => Some("潜行 / 下降"),
        "Attack / mine" => Some("攻击 / 挖掘"),
        "Use / place" => Some("使用 / 放置"),
        "Chat" => Some("聊天"),
        "Touch settings" => Some("触控设置"),
        "Inventory" => Some("背包"),
        "Debug overlay (F3)" => Some("调试界面（F3）"),
        "Camera perspective (F5)" => Some("视角切换（F5）"),
        "Swap hands" => Some("交换手"),
        "Raise shield" => Some("举盾"),
        // Button inspector statuses & preset editor
        "Delete Button" => Some("删除按钮"),
        "Visible: YES" => Some("可见：是"),
        "Visible: NO" => Some("可见：否"),
        "Mode: Toggle" => Some("模式：切换"),
        "Mode: Hold" => Some("模式：按住"),
        "Swipe: ON" => Some("滑动：开"),
        "Swipe: OFF" => Some("滑动：关"),
        "Pass-Thru: ON" => Some("透传：开"),
        "Pass-Thru: OFF" => Some("透传：关"),
        "Reset Shape & Scale" => Some("重置形状与缩放"),
        "Inactive (Cleared)" => Some("未激活（已清除）"),
        "Keyboard Key" => Some("键盘按键"),
        "Mouse & Actions" => Some("鼠标与动作"),
        "Clear / Unassign Slot" => Some("清除 / 解绑槽位"),
        "Custom Preset" => Some("自定义预设"),
        "Discard & Exit" => Some("放弃并退出"),
        "Reset Canvas to Default Layout" => Some("画布恢复默认布局"),
        "Snap Grid" => Some("吸附网格"),
        "Tap to type" => Some("点按输入"),
        // ---- control preset / key binding dialogs (touch_ui.rs) ----
        "Discard" => Some("放弃"),
        "Create New" => Some("新建"),
        "Replace & Save" => Some("替换并保存"),
        "Create New Preset & Save" => Some("新建预设并保存"),
        "NEW PRESET NAME" => Some("新预设名称"),
        "Option A: Replace existing preset (Protected)" => {
            Some("方案 A：替换现有预设（受保护）")
        }
        "Option A: Replace existing preset" => Some("方案 A：替换现有预设"),
        "OPTION B: CREATE A NEW PRESET AS..." => Some("方案 B：新建预设并另存为…"),
        "Tap Name or Desc to type; press Enter, then tap Create New Preset." => {
            Some("点按名称或描述输入，按回车后点「新建预设并保存」。")
        }
        "Default layout cannot be overwritten. Please create a new preset below." => {
            Some("默认布局不可覆盖，请在下方新建一个预设。")
        }
        "Duplicate preset names are not allowed. Save to replace the current one?" => {
            Some("不允许重名预设。是否保存并替换现有那一份？")
        }
        "Controls with the same name are not allowed. Save to replace the current one?" => {
            Some("不允许同名控制方案。是否保存并替换现有那一份？")
        }
        "Send Custom Input — Choose Input Type" => Some("发送自定义输入 — 选择输入类型"),
        "Send Custom Input — Full PC Keyboard (Tap or Swipe)" => {
            Some("发送自定义输入 — 完整 PC 键盘（点按或滑动）")
        }
        "Send Custom Input — Mouse Buttons, Wheel & Actions" => {
            Some("发送自定义输入 — 鼠标按键、滚轮与动作")
        }
        "MCPE Custom Button — Choose Exclusive Binding" => {
            Some("MCPE 自定义按钮 — 选择独占绑定")
        }
        "MCPE Exclusive Keyboard Binding (Clears Mouse)" => {
            Some("MCPE 独占键盘绑定（将清除鼠标绑定）")
        }
        "MCPE Exclusive Mouse/Action Binding (Clears Keyboard Binding)" => {
            Some("MCPE 独占鼠标/动作绑定（将清除键盘绑定）")
        }
        "Tap any physical key, use System Keyboard, or pick from the PC layout below." => {
            Some("可直接按任意物理键、使用系统键盘，或从下方 PC 键位中选取。")
        }
        "Exclusive binding: Keyboard OR Mouse (selecting one clears the other)." => {
            Some("独占绑定：键盘或鼠标二选一（选中其一会清除另一个）。")
        }
        "Each GoyControl button can trigger up to 3 Keyboard or Mouse events simultaneously." => {
            Some("每个 GoyControl 按钮最多可同时触发 3 个键盘或鼠标事件。")
        }
        // ---- import / export dialogs (documents.rs) ----
        "Import cancelled" => Some("导入已取消"),
        "Export cancelled" => Some("导出已取消"),
        "Replace" => Some("替换"),
        "Keep both" => Some("保留两者"),
        "Processing package..." => Some("正在处理安装包…"),
        "Importing file..." => Some("正在导入文件…"),
        "Importing folder..." => Some("正在导入文件夹…"),
        "Importing package..." => Some("正在导入安装包…"),
        "Importing control preset..." => Some("正在导入控制预设…"),
        "Exporting file..." => Some("正在导出文件…"),
        "Processing file..." => Some("正在处理文件…"),
        "Fetching file..." => Some("正在获取文件…"),
        "File or folder exists" => Some("文件或文件夹已存在"),
        "Content files changed. Reload packs to apply." => {
            Some("内容文件已变更，请重新加载资源包以生效。")
        }
        "Choose a skin or cape PNG" => Some("选择皮肤或披风 PNG"),
        "Choose a file to import into this folder" => Some("选择要导入此文件夹的文件"),
        "Choose a folder to import into this directory" => Some("选择要导入此目录的文件夹"),
        "Finish or cancel the current import first" => Some("请先完成或取消当前导入"),
        "Android document picker is unavailable" => Some("安卓文件选择器不可用"),
        "Android folder picker is unavailable" => Some("安卓文件夹选择器不可用"),
        "Could not read the selected document" => Some("无法读取所选文件"),
        "Unsupported document URI" => Some("不支持的文件地址"),
        "Selected file has the wrong extension for this folder" => {
            Some("所选文件扩展名与该文件夹不匹配")
        }
        "File already exists: choose Keep both, Replace or Cancel" => {
            Some("文件已存在：请选择「保留两者」「替换」或「取消」")
        }
        "Import completed. Enable it in Installed or game settings." => {
            Some("导入完成，请在「已安装」或游戏设置中启用。")
        }
        "Choose a ZIP pack, .hshader shader pack or sandboxed .hmod matching this folder" => {
            Some("请选择与当前文件夹匹配的 ZIP 资源包、.hshader 光影包或沙箱格式 .hmod")
        }
        "Folder copy failed:" => Some("文件夹复制失败："),
        "Running real Horizon Native Compiler..." => Some("正在运行 Horizon 原生编译器…"),
        "Running real-time Horizon Native Compiler..." => Some("正在运行 Horizon 原生编译器…"),
        "Unpacking world archive into saves/..." => Some("正在将世界存档解包到 saves/ …"),
        "Please wait, copying files into profile directory..." => {
            Some("请稍候，正在把文件复制到配置目录…")
        }
        "Select a control preset (.json) file..." => Some("选择控制预设文件（.json）…"),
        "Choose a control preset (.json) — auto-detects MCPE or GoyControl" => {
            Some("选择控制预设（.json）— 自动识别 MCPE 或 GoyControl")
        }
        // ---- bulk UI sweep ----
        "ACTIVE PROFILE & INPUT HOST" => Some("当前配置与输入宿主"),
        "ANIMATION & MOTION STATE" => Some("动画与动效状态"),
        "APPEARANCE, DPI SCALING & MOTION" => Some("外观、DPI 缩放与动效"),
        "CAMERA LOOK & AIMING SENSITIVITY" => Some("视角与瞄准灵敏度"),
        "CUSTOM GRADIENT DIRECTION & COLOR STOPS" => Some("自定义渐变方向与色标"),
        "CUSTOM SOLID BACKGROUND & SURFACE COLORS" => Some("自定义纯色背景与界面颜色"),
        "DIAGNOSTICS SUMMARY & LAST HANDLED ERROR" => Some("诊断摘要与最近处理的错误"),
        "DISPLAY, RESOLUTION & RENDERER PIPELINE" => Some("显示、分辨率与渲染管线"),
        "GRAPHICS & DISPLAY PIPELINE" => Some("图形与显示管线"),
        "HARDWARE" => Some("硬件"),
        "IN-GAME GRAPHICS, DISTANCES & MOTION" => Some("游戏内画质、视距与动效"),
        "LAYOUT STUDIO, IMPORT & EXPORT PRESETS" => Some("布局工坊、导入与导出预设"),
        "LOW-LATENCY INPUT, STREAMING & SCHEDULER" => Some("低延迟输入、串流与调度"),
        "MOVEMENT, HUD SCALE & ERGONOMICS" => Some("移动、HUD 缩放与操作手感"),
        "PERFORMANCE & UPLOAD BOOST" => Some("性能与上传加速"),
        "PERFORMANCE PROFILES & GPU PIPELINE" => Some("性能配置与 GPU 管线"),
        "POINTER & GYRO" => Some("指针与陀螺仪"),
        "PROFILES, WORKER THREADS & STORAGE" => Some("配置、工作线程与存储"),
        "RUNTIME HEALTH & CRASH DIAGNOSTICS" => Some("运行健康与崩溃诊断"),
        "VIRTUAL MOUSE & GYROSCOPE MOTION" => Some("虚拟鼠标与陀螺仪动效"),
        "FRAME TELEMETRY & WORLD STORAGE" => Some("帧遥测与世界存储"),
        "BUTTON STYLE, ICON BADGE & OPACITY" => Some("按钮样式、图标角标与不透明度"),
        "SHAPE GEOMETRY, STROKE & ASPECT RATIO" => Some("形状几何、描边与宽高比"),
        "KEYBOARD BINDING (EXCLUSIVE)" => Some("键盘绑定（独占）"),
        "MOUSE / ACTION BINDING (EXCLUSIVE)" => Some("鼠标 / 动作绑定（独占）"),
        "BUTTON COLOR" => Some("按钮颜色"),
        "STROKE COLOR" => Some("描边颜色"),
        "SCALE %" => Some("缩放 %"),
        "SHADER" => Some("光影"),
        "Accept" => Some("接受"),
        "Action: Advancements (L)" => Some("动作：进度（L）"),
        "Action: Attack / Mine" => Some("动作：攻击 / 挖掘"),
        "Action: Command (/)" => Some("动作：指令（/）"),
        "Action: Debug Info (F3)" => Some("动作：调试信息（F3）"),
        "Action: Drop Item (Q)" => Some("动作：丢弃物品（Q）"),
        "Action: Hide HUD (F1)" => Some("动作：隐藏 HUD（F1）"),
        "Action: Inventory (E)" => Some("动作：背包（E）"),
        "Action: Jump" => Some("动作：跳跃"),
        "Action: Open Chat (T)" => Some("动作：打开聊天（T）"),
        "Action: Perspective (F5)" => Some("动作：切换视角（F5）"),
        "Action: Pick Block" => Some("动作：选取方块"),
        "Action: Player List" => Some("动作：玩家列表"),
        "Action: Screenshot (F2)" => Some("动作：截图（F2）"),
        "Action: Sneak" => Some("动作：潜行"),
        "Action: Sprint" => Some("动作：疾跑"),
        "Action: Swap Hands (F)" => Some("动作：交换副手（F）"),
        "Action: Use / Place" => Some("动作：使用 / 放置"),
        "Area: Fixed" => Some("区域：固定"),
        "Area: Follow" => Some("区域：跟随"),
        "Area: Mid-Left" => Some("区域：左侧中部"),
        "Area: Right Side" => Some("区域：右侧"),
        "Move: D-Pad" => Some("移动：方向键"),
        "Move: Joystick" => Some("移动：摇杆"),
        "Move: Tap Stick" => Some("移动：点按摇杆"),
        "Left Click (LMB)" => Some("左键点击（LMB）"),
        "Right Click (RMB)" => Some("右键点击（RMB）"),
        "Middle Click (MMB)" => Some("中键点击（MMB）"),
        "Mouse 4 (Back)" => Some("鼠标 4（后退）"),
        "Mouse 5 (Forward)" => Some("鼠标 5（前进）"),
        "Scroll Wheel Up" => Some("滚轮上滚"),
        "Scroll Wheel Down" => Some("滚轮下滚"),
        "Mouse Look Area" => Some("鼠标视角区域"),
        "Unassigned" => Some("未分配"),
        "HoldF3" => Some("按住 F3"),
        "Debug/Cmd" => Some("调试/指令"),
        "Sys Key" => Some("系统键"),
        "Swap/Drop" => Some("交换/丢弃"),
        "Use/Potion" => Some("使用/药水"),
        "Text Only" => Some("仅文本"),
        "Grid Snap: ON" => Some("网格吸附：开"),
        "Grid Snap: OFF" => Some("网格吸附：关"),
        "Snap to Grid & Neighbor Buttons: ON" => Some("吸附到网格与相邻按钮：开"),
        "Snap to Grid & Neighbor Buttons: OFF" => Some("吸附到网格与相邻按钮：关"),
        "Front" => Some("正面"),
        "Hidden: HIDE" => Some("隐藏状态：隐藏"),
        "Hidden: SHOWN" => Some("隐藏状态：显示"),
        "Download cancelled" => Some("下载已取消"),
        "Update & Install" => Some("更新并安装"),
        "No items selected to delete." => Some("未选中要删除的项目。"),
        "Name cannot be empty." => Some("名称不能为空。"),
        "Name cannot contain slashes or special path characters." => Some("名称不能包含斜杠或路径特殊字符。"),
        "Name is too long." => Some("名称过长。"),
        "Invalid filename" => Some("文件名无效"),
        "Invalid folder name" => Some("文件夹名无效"),
        "This name is reserved by the Horizon launcher." => Some("该名称已被 Horizon 启动器保留。"),
        "Hidden or system names starting with '.' are not allowed." => Some("不允许使用以「.」开头的隐藏或系统名称。"),
        "Open game & world folders" => Some("打开游戏与世界文件夹"),
        "Worlds" => Some("世界"),
        "World Data" => Some("世界数据"),
        "World backup & file manager" => Some("世界备份与文件管理器"),
        "Port & Compile" => Some("移植并编译"),
        "Port / Inspect" => Some("移植 / 检查"),
        "Native .so Build" => Some("原生 .so 构建"),
        "Imported World" => Some("已导入世界"),
        "Vanilla touch sprites, D-Pad & thumbstick" => Some("原版触控图标、方向键与摇杆"),
        "Switch between touchscreen HUD and physical mouse/keyboard" => Some("在触屏 HUD 与实体鼠标/键盘之间切换"),
        "Keep movement controls active while inventory is open" => Some("打开背包时保持移动控制可用"),
        "Pooled audio & mesh buffer cache ceiling" => Some("音频与网格缓冲区缓存上限"),
        "Automatic rotation" => Some("自动旋转"),
        "Rendering backend (Vulkan / GLES)" => Some("渲染后端（Vulkan / GLES）"),
        "Portrait (sensor)" => Some("竖屏（重力感应）"),
        "Portrait (reversed)" => Some("竖屏（反向）"),
        "Landscape (sensor)" => Some("横屏（重力感应）"),
        "Landscape (reversed)" => Some("横屏（反向）"),
        "Preferences" => Some("偏好"),
        "Enter a percentage from 25 to 100" => Some("请输入 25 到 100 之间的百分比"),
        "Enter a whole percentage from 25 to 100" => Some("请输入 25 到 100 之间的整数百分比"),
        "Avoid camera cutout / notch" => Some("避开摄像头挖孔 / 刘海"),
        "Live renderer pipeline, profile state, error log & telemetry status" => Some("渲染管线、配置状态、错误日志与遥测状态实时概览"),
        "Diagnostics & Runtime Health Summary" => Some("诊断与运行健康摘要"),
        "Open interactive Diagnostics & Runtime Health Summary dialog" => Some("打开交互式诊断与运行健康摘要"),
        "Export diagnostic report (.zip)" => Some("导出诊断报告（.zip）"),
        "Inspect logs & device summary" => Some("查看日志与设备摘要"),
        "Example" => Some("示例"),
        "Threads" => Some("线程数"),
        "None — last session exited cleanly with zero unhandled errors." => Some("无 — 上次会话正常退出，未出现未处理的错误。"),
        "Edit Preset Name & Description" => Some("编辑预设名称与描述"),
        "Copy Preset Layout — Enter Name & Description" => Some("复制预设布局 — 输入名称与描述"),
        "Create Independent Preset Copy" => Some("创建独立的预设副本"),
        "Save Preset (Replace / Save As...)" => Some("保存预设（替换 / 另存为…）"),
        "Save Preset Details" => Some("保存预设详情"),
        "Unsaved Layout Changes" => Some("布局改动尚未保存"),
        "You have modified your control layout in this session." => Some("本次会话中你修改了控制布局。"),
        "Archive / Pack (.zip)" => Some("压缩包 / 资源包（.zip）"),
        "Binary file (text preview is enabled for .txt, .toml, and .json files)." => Some("二进制文件（.txt、.toml 与 .json 可预览文本）。"),
        "Go to the parent folder" => Some("返回上级文件夹"),
        "Go up one folder" => Some("返回上级文件夹"),
        "Open the system Files app, then Horizon Android / Reports." => Some("打开系统「文件」应用，然后进入 Horizon Android / Reports。"),
        "Choose a file in Android file picker (or tap Cancel)..." => Some("在安卓文件选择器中选择文件（或点取消）…"),
        "Choose destination in Android file manager..." => Some("在安卓文件管理器中选择目标位置…"),
        "Select save destination in Android file manager..." => Some("在安卓文件管理器中选择保存位置…"),
        "Select skin or cape PNG..." => Some("选择皮肤或披风 PNG…"),
        "Choose a PNG skin or cape" => Some("选择 PNG 皮肤或披风"),
        "Reading selected file from Android storage..." => Some("正在从安卓存储读取所选文件…"),
        "Resolving selected folder..." => Some("正在解析所选文件夹…"),
        "Scanning folder structure..." => Some("正在扫描文件夹结构…"),
        "Validating package manifest and assets..." => Some("正在校验安装包清单与资源…"),
        "Writing archive to chosen location..." => Some("正在把压缩包写入所选位置…"),
        "Finish or cancel the current file operation first" => Some("请先完成或取消当前文件操作"),
        "Destination is not a valid folder." => Some("目标不是有效的文件夹。"),
        "Target path is not a valid directory." => Some("目标路径不是有效的目录。"),
        "Selected folder was empty or inaccessible" => Some("所选文件夹为空或无法访问"),
        "The selected item no longer exists." => Some("所选项目已不存在。"),
        "Too many duplicate filenames in destination folder." => Some("目标文件夹中重名文件过多。"),
        "Too many filename conflicts" => Some("文件名冲突过多"),
        "Too many files in one folder to list safely" => Some("单个文件夹文件过多，无法安全列出"),
        "Only directories can be exported as a folder zip." => Some("只有文件夹可以导出为目录压缩包。"),
        "Only regular files can be exported." => Some("只有普通文件可以导出。"),
        "No pending export data" => Some("没有待导出的数据"),
        "Package has an invalid ID or filename" => Some("安装包 ID 或文件名无效"),
        "Invalid content folder" => Some("内容文件夹无效"),
        "Content import" => Some("内容导入"),
        "Content export" => Some("内容导出"),
        "Folder import" => Some("文件夹导入"),
        "File export" => Some("文件导出"),
        _ => None,
    }
}

/// Translate composed (`format!`) strings the exact table cannot match:
/// chips, status lines, pagination and meta tags with interpolated numbers.
fn pattern(text: &str) -> Option<String> {
    fn leading_int(s: &str) -> Option<(String, String)> {
        let n: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
        if n.is_empty() {
            return None;
        }
        Some((n.clone(), s[n.len()..].to_owned()))
    }
    let is_int = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());

    // Skins (0) / Capes (0)
    if let Some(rest) = text.strip_prefix("Skins (") {
        if let Some(n) = rest.strip_suffix(')') {
            return Some(format!("皮肤（{n}）"));
        }
    }
    if let Some(rest) = text.strip_prefix("Capes (") {
        if let Some(n) = rest.strip_suffix(')') {
            return Some(format!("披风（{n}）"));
        }
    }

    // Renderer: Vulkan / compatibility
    if let Some(rest) = text.strip_prefix("Renderer: ") {
        let rest = zh(rest).unwrap_or(rest);
        return Some(format!("渲染器：{rest}"));
    }

    // Controls: MCPE (Default) (Default preset)
    if let Some(rest) = text.strip_prefix("Controls: ") {
        if let Some((style, preset)) = rest.rsplit_once(" (") {
            if let Some(preset) = preset.strip_suffix(')') {
                let style = zh(style).unwrap_or(style);
                return Some(format!("控制：{style}（{preset}）"));
            }
        }
        return Some(format!("控制：{rest}"));
    }

    // Hero sub: Minecraft 26.3 • Profile 1 • Vulkan / compatibility
    if text.contains(" • Profile ") || text.starts_with("Profile ") {
        let translated: Vec<String> = text
            .split(" • ")
            .map(|seg| {
                if let Some(rest) = seg.strip_prefix("Profile ") {
                    format!("档案 {rest}")
                } else {
                    zh(seg).unwrap_or(seg).to_owned()
                }
            })
            .collect();
        return Some(translated.join(" • "));
    }
    if let Some(rest) = text.strip_prefix("Profile ") {
        return Some(format!("档案 {rest}"));
    }

    // • Active Profile Mods: 3 enabled (.hnmod / .hmod)
    if let Some(rest) = text.strip_prefix("• Active Profile Mods: ") {
        if let Some((n, _)) = rest.split_once(' ') {
            if is_int(n) {
                return Some(format!("• 当前档案模组：已启用 {n} 个（.hnmod / .hmod）"));
            }
        }
    }

    // • Shaders: 2 active • 60 Built-in Mods Ready
    if let Some(rest) = text.strip_prefix("• Shaders: ") {
        if let Some((n, _)) = rest.split_once(' ') {
            if is_int(n) {
                return Some(format!("• 光影：{n} 个启用 • 60 个内置模组就绪"));
            }
        }
    }

    // Numbered status lines.
    if let Some((n, rest)) = leading_int(text) {
        if rest.starts_with(" Horizon mods available") {
            return Some(format!("{n} 个 Horizon 模组可用（每页 10 个）— 点按安装以启用"));
        }
        if rest.starts_with(" Horizon Native Shaders") {
            return Some(format!("{n} 个 Horizon 原生光影（.hshader）— 点按安装以启用"));
        }
        if rest.starts_with(" results") {
            return Some(format!("{n} 个结果 — 点按安装以下载"));
        }
    }

    // Page 1 of 7  •  Showing 1–10 of 64
    if let Some(rest) = text.strip_prefix("Page ") {
        if let Some((a, rest)) = rest.split_once(" of ") {
            if let Some((b, rest)) = rest.split_once("  •  Showing ") {
                if let Some((cd, e)) = rest.rsplit_once(" of ") {
                    if let Some((c, d)) = cd.split_once('–') {
                        return Some(format!("第 {a} / {b} 页  •  显示 {c}–{d} / {e}"));
                    }
                }
            }
        } else if let Some((a, rest)) = rest.split_once("  •  ") {
            if let Some((n, _)) = rest.split_once(' ') {
                return Some(format!("第 {a} 页  •  每页 {n} 个"));
            }
        }
    }

    // Source • 12 downloads • Tap for versions & screenshots
    if let Some(rest) = text.strip_suffix(" • Tap for versions & screenshots") {
        if let Some((source, rest)) = rest.split_once(" • ") {
            if let Some((n, _)) = rest.split_once(' ') {
                if is_int(n) {
                    return Some(format!("{source} • {n} 下载量 • 点按查看版本与截图"));
                }
            }
        }
    }
    if let Some(source) = text.strip_suffix(" • Tap for versions, description & screenshots") {
        return Some(format!("{source} • 点按查看版本、描述与截图"));
    }

    // Folder  •  3 item(s)  •  Tap to open
    if let Some(rest) = text.strip_prefix("Folder  •  ") {
        if let Some((n, _)) = rest.split_once(' ') {
            if is_int(n) {
                return Some(format!("文件夹  •  {n} 项  •  点按打开"));
            }
        }
    }

    // Wardrobe status lines.
    if let Some(rest) = text.strip_prefix("Active Local: ") {
        return Some(format!("当前本地：{rest}"));
    }
    if let Some(rest) = text.strip_prefix("Active Cloud Cape: ") {
        return Some(format!("当前云端披风：{rest}"));
    }
    if let Some(rest) = text.strip_prefix("Cloud Profile (") {
        if let Some(name) = rest.strip_suffix(')') {
            return Some(format!("云端档案（{name}）"));
        }
    }

    // ---- import / export pipeline (documents.rs) ----
    if let Some(rest) = text.strip_prefix("Import failed: ") {
        let rest = pattern(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("导入失败：{rest}"));
    }
    if let Some(rest) = text.strip_prefix("Export failed: ") {
        let rest = pattern(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("导出失败：{rest}"));
    }
    if let Some(rest) = text.strip_prefix("Select ") {
        if let Some(kind) = rest.strip_suffix(" file...") {
            let kind = zh(kind).unwrap_or(kind);
            return Some(format!("选择{kind}文件…"));
        }
    }
    if let Some(rest) = text.strip_prefix("Choose a ") {
        if let Some(kind) = rest.strip_suffix(" file") {
            let kind = zh(kind).unwrap_or(kind);
            return Some(format!("选择{kind}文件"));
        }
    }
    if let Some(rest) = text.strip_prefix("Importing ") {
        if let Some(kind) = rest.strip_suffix("...") {
            if let Some(kind) = zh(kind) {
                return Some(format!("正在导入{kind}…"));
            }
        }
    }
    if let Some(rest) = text.strip_prefix("Verifying ") {
        if let Some(kind) = rest.strip_suffix("...") {
            if let Some(kind) = zh(kind) {
                return Some(format!("正在校验{kind}…"));
            }
        }
    }
    if let Some(rest) = text.strip_prefix("Importing '") {
        if let Some((name, _)) = rest.split_once("'...") {
            return Some(format!("正在导入「{name}」…"));
        }
    }
    if let Some(rest) = text.strip_prefix("Copied ") {
        if let Some((kib, _)) = rest.split_once(" KiB of '") {
            return Some(format!("已复制 {kib} KiB…"));
        }
    }
    if let Some(rest) = text.strip_prefix("Imported folder '") {
        if let Some((name, _)) = rest.split_once("' successfully!") {
            return Some(format!("已成功导入文件夹「{name}」！"));
        }
    }
    if let Some(rest) = text.strip_prefix("Imported '") {
        if let Some((name, _)) = rest.split_once("' but Horizon could not convert it") {
            return Some(format!(
                "已导入「{name}」，但 Horizon 无法将其转换为游戏模组 — 已存为未启用。"
            ));
        }
        if let Some((name, _)) = rest.split_once("' into current folder.") {
            return Some(format!("已将「{name}」导入当前文件夹。"));
        }
        if let Some((name, _)) = rest.split_once("' into ") {
            return Some(format!("已导入「{name}」并已启用。"));
        }
    }
    if let Some(rest) = text.strip_prefix("Modpack exceeds ") {
        if let Some((mib, _)) = rest.split_once(" MiB; import its mods individually instead") {
            return Some(format!("整合包超过 {mib} MiB，请改为逐个导入其中的模组"));
        }
    }
    if let Some(rest) = text.strip_prefix("Horizon mod exceeds ") {
        if let Some((mib, _)) = rest.split_once(" MiB; import a modpack") {
            return Some(format!(
                "Horizon 模组超过 {mib} MiB，内容较多时请改用整合包（.mrpack / .hpack）导入"
            ));
        }
    }
    if let Some(rest) = text.strip_prefix("horizon-port-pack: Ported '") {
        if let Some((name, _)) = rest.split_once("' (") {
            return Some(format!("已完成整合包「{name}」的移植，进入游戏即可使用！"));
        }
    }
    if let Some(rest) = text.strip_prefix("Installed Horizon Modpack '") {
        if let Some((name, _)) = rest.split_once("' (") {
            return Some(format!("已安装 Horizon 整合包「{name}」，进入游戏即可使用！"));
        }
    }
    if let Some(rest) = text.strip_prefix("Auto-compiled & enabled '") {
        if let Some((name, _)) = rest.split_once("' (") {
            return Some(format!("已自动编译并启用「{name}」，进入游戏即可使用！"));
        }
        if let Some((name, _)) = rest.split_once("' -> ") {
            return Some(format!("已自动编译并启用「{name}」，进入游戏即可使用！"));
        }
    }
    if text.starts_with("Porting .mrpack") {
        return Some("正在移植 .mrpack 整合包…".into());
    }
    if let Some(rest) = text.strip_prefix("Imported ") {
        if let Some((what, _)) = rest.split_once(" into ") {
            return Some(format!("已导入 {what} 并已启用。"));
        }
    }

    if let Some(rest) = text.strip_prefix("Folder copy failed: ") {
        let rest = pattern(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("文件夹复制失败：{rest}"));
    }
    if let Some(rest) = text.strip_prefix("Compiling mod '") {
        if let Some((name, _)) = rest.split_once("'...") {
            return Some(format!("正在编译模组「{name}」…"));
        }
    }
    if let Some(rest) = text.strip_prefix("Extracting world '") {
        if let Some((name, _)) = rest.split_once("'...") {
            return Some(format!("正在解包世界存档「{name}」…"));
        }
    }
    if let Some(rest) = text.strip_prefix("Importing folder (") {
        if let Some(counts) = rest.split(')').next() {
            return Some(format!("正在导入文件夹（{counts}）…"));
        }
    }
    if let Some(rest) = text.strip_prefix("Copying: ") {
        return Some(format!("正在复制：{rest}"));
    }
    if let Some(label) = text
        .strip_prefix("Archive is not a ")
        .and_then(|r| r.strip_suffix(" package (required files must be at the ZIP root)"))
    {
        let label = zh(label).unwrap_or(label);
        return Some(format!("压缩包不是有效的{label}包（必需文件须位于 ZIP 根目录）"));
    }

    // ---- control preset dialogs ----
    if let Some(rest) = text.strip_prefix("Assign Event Slot #") {
        if let Some(slot) = rest.split(' ').next() {
            return Some(format!("分配事件槽位 #{slot} — 选择输入类型"));
        }
    }
    if let Some(rest) = text.strip_prefix("Event Slot #") {
        if let Some(slot) = rest.split(' ').next() {
            return Some(format!("事件槽位 #{slot} — 鼠标按键、滚轮、视角与动作"));
        }
    }
    if let Some(rest) = text.strip_prefix("A control preset named '") {
        if let Some((name, _)) = rest.split_once("' already exists in ") {
            return Some(format!("已存在名为「{name}」的控制预设，位于该样式下。"));
        }
        if let Some((name, _)) = rest.split_once("' already exists.") {
            return Some(format!("已存在名为「{name}」的控制预设。"));
        }
    }
    if let Some(rest) = text.strip_prefix("Save ") {
        if let Some((style, preset)) = rest.split_once(" Layout — ") {
            let style = zh(style).unwrap_or(style);
            return Some(format!("保存{style}布局 — {preset}"));
        }
    }
    if let Some(rest) = text.strip_prefix("Update '") {
        if let Some((name, _)) = rest.split_once("' in controls/") {
            return Some(format!("更新 controls/ 中的「{name}」"));
        }
    }
    if let Some((head, preset)) = text.split_once(" Editor — Preset: ") {
        let head = zh(head).unwrap_or(head);
        return Some(format!("{head}编辑器 — 预设：{preset}"));
    }

    // ---- file manager counts & dialogs ----
    if let Some(rest) = text.strip_prefix("Delete (") {
        if let Some(n) = rest.strip_suffix(')') {
            return Some(format!("删除（{n}）"));
        }
    }
    if let Some((head, rest)) = text.split_once(" — ") {
        if let Some(en) = zh(head) {
            let tail = pattern(rest).unwrap_or_else(|| rest.to_owned());
            return Some(format!("{en} — {tail}"));
        }
    }

    if let Some(rest) = text.strip_prefix("Android file picker opened for ") {
        if let Some((kind, _)) = rest.split_once(" — choose a file, then come back.") {
            let kind = zh(kind).unwrap_or(kind);
            return Some(format!("已为{kind}打开安卓文件选择器 — 选好文件后返回即可。"));
        }
    }

    // Composed touch-control hub / inspector labels.
    if let Some(rest) = text.strip_prefix("Active: ") {
        let rest = zh(rest).unwrap_or(rest);
        return Some(format!("当前：{rest}"));
    }
    if let Some(rest) = text.strip_prefix("Preset: ") {
        return Some(format!("预设：{rest}"));
    }
    if let Some(rest) = text.strip_prefix("MCPE Custom Button — ") {
        return Some(format!("MCPE 自定义按钮 — {rest}"));
    }
    if let Some(rest) = text.strip_prefix("GoyControl Button — ") {
        return Some(format!("GoyControl 按钮 — {rest}"));
    }
    if let Some(rest) = text.strip_prefix("MCPE Component — ") {
        return Some(format!("MCPE 组件 — {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Button: ") {
        return Some(format!("按钮：{rest}"));
    }
    if let Some(rest) = text.strip_prefix("Joystick Active Zone: ") {
        let rest = zh(rest).unwrap_or(rest);
        return Some(format!("摇杆活动区域：{rest}"));
    }
    if let Some(rest) = text.strip_prefix("Active Zone: ") {
        return Some(format!("活动区域：{rest}"));
    }
    if let Some(name) = text.strip_suffix(" (Drag corners/edges to resize)") {
        return Some(format!("{name}（拖动角点/边缘调整大小）"));
    }
    if let Some(rest) = text.strip_prefix("Tilt Multiplier (") {
        if let Some((pct, _)) = rest.split_once("%)") {
            return Some(format!("倾斜倍率（{pct}%）— 点按左（−）或右（+）"));
        }
    }

    // Changelog header: CHANGELOG — MINECRAFT 26.3 • HORIZON ANDROID v1.0 (DOWNLOADED)
    if text.contains("CHANGELOG") || text.contains("HORIZON ANDROID") {
        let s = text
            .replace("CHANGELOG —", "更新日志 —")
            .replace("HORIZON ANDROID", "HORIZON 安卓版")
            .replace(" (DOWNLOADED)", "（已下载）");
        return Some(s);
    }

    None
}

/// `text` in the shell's language: Chinese when `chinese`, the original otherwise.
pub fn localize(text: &str, chinese: bool) -> Cow<'_, str> {
    if !chinese {
        return Cow::Borrowed(text);
    }
    // Long descriptions are drawn word-wrapped per line; the table keys are the
    // whole strings, so a partial line falls back to English rather than to a
    // half-translated sentence.
    match zh(text) {
        Some(chinese) => Cow::Borrowed(chinese),
        None => match pattern(text) {
            Some(chinese) => Cow::Owned(chinese),
            None => Cow::Borrowed(text),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_all_chinese_and_nonempty() {
        for (en, cn) in [("Settings", zh("Settings")), ("Back", zh("Back"))] {
            let cn = cn.expect(en);
            assert!(!cn.is_empty(), {en});
            assert!(cn.chars().any(|c| !c.is_ascii()), "{en} -> {cn} is not translated");
        }
        assert_eq!(zh("vulkan"), None);
    }
}
