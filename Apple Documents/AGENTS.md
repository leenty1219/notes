# 给 AI 的说明:本地 Apple 文档镜像怎么用

这个目录是 developer.apple.com 官方文档的离线副本(`docs/` 纯 Markdown + `index.db` SQLite FTS5 索引)。
**查 Apple API 时优先用这里,不要先怀疑网络——先本地查,查不到再去网上。**

## 三步查文档

```bash
cd "/Users/zhoukai/Documents/notes/Apple Documents"

# 1) 找页面(标题/摘要,毫秒级,支持 camelCase 拆词)
python3 appledocs.py search onAppear -f swiftui
python3 appledocs.py search "spring animation" -n 5

# 2) 读页面(路径或标题都行)
python3 appledocs.py show /documentation/swiftui/view/onappear\(perform:\)
python3 appledocs.py show docs/swiftui/animation/spring.md        # 也可以直接 read 文件

# 3) 全文找(示例代码、参数名、常量名)
python3 appledocs.py grep "containerBackground" -n 10
python3 appledocs.py grep "NSApplicationDelegate" -f appkit
```

## 直接读文件的路径规则

文档 URL 的路径 = 文件路径(小写,`/` → 目录):

```
/documentation/swiftui/view/onappear(perform:)   -> docs/swiftui/view/onappear(perform_)~89f0c9.md
/documentation/objectivec/ns_object                -> docs/objectivec/ns_object.md
```

- 文件名里的 `~xxxxxx` 是 Apple 区分同名重载的哈希(对应 URL 里的 `-xxxxxx`),不要自己猜,
  用 `search` 打印出来的 `docs/...` 路径最稳。
- 每个页面顶部有 YAML frontmatter(`title/path/url/kind/module/platforms`),正文里所有交叉引用
  都是相对路径 Markdown 链接,可以顺着 Topics 往下读。

## 覆盖范围

`objc`(Objective-C Runtime 等)、`swift`(标准库)、`swiftui`、`foundation`、`uikit`、`appkit`、
以及 developer.apple.com 上 `technologies.json` 列出的**全部框架**。查有哪些:

```bash
python3 appledocs.py list                  # 框架 + 页面数
python3 appledocs.py list swiftui          # 某框架下所有页面
python3 appledocs.py stats
```

## 什么时候需要同步

- 用户问到"最新版本才有"的 API,而本地 `show`/`search` 找不到时:先跑同步,再重查。
- Apple 发布新框架 / 新技术(WWDC 之后):`sync` 每次都会重新拉 `technologies.json`,新框架自动加入。
- 看到页面版本明显落后(比如 iOS 26 beta API 缺失):同步之后再判断,别直接下结论。

```bash
python3 appledocs.py sync                          # 增量更新全部(只重新检查旧页面,新增/下线自动处理)
python3 appledocs.py sync -f swiftui uikit         # 只更新指定框架(快)
python3 appledocs.py sync --fast                   # 只补新增 + 删下线,不复查已有页面(最快)
python3 appledocs.py sync --fresh-hours 24         # 24h 内检查过的跳过,适合每天跑
python3 appledocs.py changes --since "7 days ago"  # 看看 Apple 最近改了什么
python3 appledocs.py addroot <DocC 站点根 URL>      # 镜像 developer.apple.com 之外的 DocC 站点
```

同步不会破坏已有内容:每页带 ETag,只有 Apple 真的改了才重写文件;Apple 下线的页面会从
`docs/` 和索引里一起删除;失败页面留在 `state/runs/` 里,下次运行自动重试。

## 注意

- 答案要落到**具体页面**,给出 `docs/...` 路径或文档 URL,别凭印象回答 API 细节。
- 本地镜像的可用性标记是抓取当天的;`deprecated` / `beta` / `introducedAt` 都以页面 frontmatter 为准。
- 页面只收录 API 文档 + 文章 + 教程,不含论坛问答;论坛内容不在镜像范围内。
