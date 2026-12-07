# Apple 官方文档离线镜像(Markdown + SQLite 索引)

developer.apple.com 全站文档的本地镜像,**为 AI 检索而做**:每个页面是纯 Markdown 文件,
可以直接 `read` / `rg`,不需要浏览器、不需要 JSON 解析;搜索走 SQLite FTS5 索引(和 Dash
同一种技术),毫秒级。

## 为什么是这个结构

| 关心的问题 | 做法 |
|---|---|
| AI 能不能直接读到正文 | 每个页面 = 一个 `.md` 文件,一级标题、接口签名、参数、示例代码、Topics 列表齐全 |
| 查找会不会慢 | `index.db` 存标题/摘要/path 的 FTS5 索引,查询 <1ms;正文留给文件系统和 `rg` |
| 为什么不像 Dash 全塞进数据库 | Dash 把正文压成 HTML blob,人和 AI 都读不了;这里正文用 Markdown,只有**索引**进库。想要全文搜索就用 `rg` |
| 体积 | 单页平均 1.8 KB;iOS 白名单 69 个框架约 10 万页 → 约 200 MB 正文(索引 40 MB 左右) |
| Apple 更新怎么同步 | 每页记 ETag/Last-Modified,重跑 `sync` 时只下载真正变化的页面,并自动删除 Apple 已下线的页面 |

## 日常用法

```bash
cd "Apple Documents"

python3 appledocs.py search onAppear            # 搜索(标题/摘要/路径)
python3 appledocs.py search "spring animation" -f swiftui
python3 appledocs.py show /documentation/swiftui/view/onappear(perform:)
python3 appledocs.py show "onAppear(perform:)"   # 也接受标题
python3 appledocs.py list                       # 已镜像的框架
python3 appledocs.py list swiftui               # 某框架下所有页面
python3 appledocs.py grep "containerBackground" -n 10          # 全文(ripgrep)
python3 appledocs.py changes --since "7 days ago"             # Apple 最近改了什么
python3 appledocs.py stats
```

直接读文件(路径 = 文档 URL 的路径,小写,`/` 换成目录):

```
https://developer.apple.com/documentation/swiftui/view/onappear(perform:)
  -> docs/swiftui/view/onappear(perform_)~89f0c9.md
```

> 带 `~xxxxxx` 后缀的文件名是 Apple 用来区分同名重载页面的哈希,对应 URL 里的
> `onappear(perform:)-89f0c9`。用 `search` 查出来的 `docs/...` 路径永远是最可靠的。

全文检索(示例代码、参数说明都能命中):

```bash
rg -l "NavigationSplitView" docs/uikit docs/swiftui
rg -n "containerBackground" docs/swiftui | head
```

## 范围:按 iOS 开发裁剪(白名单)

镜像范围由 `state/keep.txt` 决定(一行一个框架名),当前 69 个,**全部支持 iOS**:
Swift 语言与运行时(objectivec/dispatch/os/observation)、Foundation/Core* 基础库、
UIKit/SwiftUI 及 widgets/notifications/charts、数据(CoreData/SwiftData/CloudKit/Combine)、
媒体(AVFoundation/AVKit/Photos/WebKit)、系统能力(MapKit/AuthenticationServices/
LocalAuthentication/Contacts/EventKit/HealthKit/PushKit/StoreKit)、测试(XCTest/Swift Testing)。

已排除:kernel/iokit/全部 `*DriverKit`/hypervisor/virtualization/iobluetooth、
Metal 全家与 OpenGL/GLKit、AppKit 及 macOS 专用框架、ARKit 等 AR/VR 框架。

- **加一个框架**:`echo swift-nio >> state/keep.txt` 后跑 `sync`(或临时 `sync -f <名字>`)
- **去掉一个框架**:从 `state/keep.txt` 删掉该行,再 `python3 appledocs.py drop <名字>`
- 白名单里所有框架都校验过可用性行,凡是"不支持 iOS/iPadOS/Mac Catalyst"的都会被清掉

## 同步 / 更新

```bash
python3 appledocs.py sync                  # 全量增量更新(只重新检查 1 小时前没查过的页面)
python3 appledocs.py sync -f swiftui uikit # 只更新几个框架
python3 appledocs.py sync --fast           # 只抓新增页面 + 删除下线页面,不复查已有页面
python3 appledocs.py sync --fresh-hours 24 # 24 小时内检查过的页面跳过,适合每天定时跑
```

- 数据源:`https://developer.apple.com/tutorials/data/<path>.json`(Apple 官网自身的 DocC 数据)
- 增量:改动的页面重新渲染,没改的页面不动;新增页面写入,下线页面连同空目录一起删除
- 每次运行的改动清单:`state/runs/<时间戳>.txt`(`A` 新增 / `U` 更新 / `R` 删除 / `F` 失败)
- 失败页面下次运行会自动重试(网络抖动很常见,`sync` 里的重试带指数退避)
- 401/404 的页面(未公开或已迁移)会被跳过,不会写坏索引
- 并发与刷新节奏可通过 `--workers`(默认 16)、`--fresh-hours` 调整

### 定时任务(可选)

`launchd` 每天凌晨 4 点增量同步一次:

```bash
cat > ~/Library/LaunchAgents/local.appledocs.sync.plist <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>local.appledocs.sync</string>
  <key>ProgramArguments</key><array>
    <string>/usr/bin/python3</string>
    <string>PLACEHOLDER/appledocs.py</string>
    <string>sync</string>
    <string>--fresh-hours</string><string>20</string>
  </array>
  <key>WorkingDirectory</key><string>PLACEHOLDER</string>
  <key>StartCalendarInterval</key><dict><key>Hour</key><integer>4</integer><key>Minute</key><integer>0</integer></dict>
  <key>StandardOutPath</key><string>PLACEHOLDER/state/launchd.log</string>
  <key>StandardErrorPath</key><string>PLACEHOLDER/state/launchd.log</string>
</dict></plist>
PLIST
# 把 PLACEHOLDER 替换成本目录绝对路径后:
launchctl load ~/Library/LaunchAgents/local.appledocs.sync.plist
```

## 目录结构

```
appledocs.py        同步 + 查询工具(仅用 Python 标准库,无第三方依赖)
docs/               镜像正文,一个页面一个 .md
  _frameworks.md    所有框架的总览(带页面数和一句话说明)
  swiftui/          框架目录,层级与文档 URL 相同
index.db            SQLite:pages 表(元数据 + ETag)+ fts 表(FTS5 索引)
state/              运行日志、上次抓取记录、CA 证书缓存
```

## 页面格式

```markdown
---
title: "onAppear(perform:)"
path: /documentation/swiftui/view/onappear(perform:)
url: https://developer.apple.com/documentation/swiftui/view/onappear(perform:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, ..."
---

# onAppear(perform:)

*Instance Method*

Adds an action to perform before this view appears.

**Availability:** iOS 13.0+, ...

```swift
nonisolated func onAppear(perform action: (() -> Void)? = nil) -> some View
```

## Parameters
...
## Topics
- [`foo`](foo.md) — 一句话摘要
```

- 声明按语言分块,平台可用性保留 `iOS 13.0+` / deprecated / beta 标记
- 正文里所有交叉引用都改写成**相对路径 Markdown 链接**,离线可跳转
- `Topics` / `Relationships` / `See Also` 保留了文档原有的导航结构,方便顺着接口继续读

## 网络说明

Apple 文档是公开的,默认**直连**(忽略 `http_proxy`/`https_proxy`,因为代理往往更慢更不稳)。
需要走代理时:`APPLEDOCS_PROXY=http://127.0.0.1:7897 python3 appledocs.py sync`。
TLS 校验始终开启;如果本机代理自行签发了证书,脚本会自动从钥匙串导出 CA 到 `state/ca.pem`。
