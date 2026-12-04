# Agent Skills 速查（mattpocock + cloudflare）

> 2026-11-12 装在 `~/.agents/skills/`，共 13 个。**自动**＝说人话命中就用；**手动**＝只能 `/skill:<name>`。
> 例子全部取自 MyMoney 仓库的真实代码、提交、配置。涉及"会发现什么"的地方只写已核对的事实，不编造结果。

| 组 | skill | 触发 | 一句话 |
|---|---|---|---|
| 一、追问对齐 | grilling | 自动 | 按轮追问，每题带推荐答案 |
| | grill-me | 手动 | grilling 的短命令入口 |
| | grill-with-docs | 手动 | 追问 + 把术语/决策写进仓库 |
| | domain-modeling | 自动 | 维护 GLOSSARY.md / ADR |
| 二、调试 | diagnosing-bugs | 自动 | 先造会变红的复现命令，再查原因 |
| 三、评审 | code-review | 自动 | 规范、需求两轴并行评审 |
| | security-audit | 自动 | 安全审计，结论分三态 |
| 四、写文档 | writing-for-agents | 自动 | 写 skill / AGENTS.md 的规范 |
| | pr | 自动 | PR / MR 描述模板 |
| | wizard | 自动 | 生成"带你一步步填配置"的脚本 |
| 五、会话与初始化 | retro | 手动 | 复盘会话，改进 agent 环境 |
| | handoff | 手动 | 压缩会话，交给下一个 agent |
| | setup-matt-pocock-skills | 手动 | 每个仓库配一次 tracker / 术语表 |

---

## 一、追问对齐：grilling / grill-me / grill-with-docs / domain-modeling

### 差异

| | grilling | grill-me | grill-with-docs | domain-modeling |
|---|---|---|---|---|
| 触发 | 自动（说到 "grill"） | 手动 | 手动 | 自动（聊术语、写 GLOSSARY / ADR 时） |
| 自己的逻辑 | 有，追问流程本体 | 无，正文只有一行 "调用 grilling" | 无，依次调用 grilling 和 domain-modeling | 有，挑战术语、记 ADR |
| 写仓库文件 | 否 | 否 | **是**：`GLOSSARY.md`、`docs/adr/*.md` | **是**：同左 |

追问流程（grilling 本体）：把方案拆成决策树，一轮只问"前提已定、现在就能问"的那批问题，每题附推荐答案，你答完再问下一轮。需要查文件、跑命令才能知道的事实，它自己派 subagent 查，只把"决策"留给你。

### 建议

- 日常只用 `/skill:grill-me`。它和 grilling 行为完全一样，只是命令好记。
- 只有这次要**沉淀术语或难逆转的决策**时，才用 `/skill:grill-with-docs`。
- grilling、domain-modeling 不需要手动叫，它们是前两个的内部零件。

### 例子（以刚提交的 `5730677699 调整记一笔余额标签在金额上方` 为题）

该提交新增了 `amountSubtitle(for:)`：账户是欠款类显示"欠款"，否则"余额"；账户币种不是本位币时追加币种代码，如"余额 USD"；`account.currency?.code` 取不到时只显示"余额"。

```
/skill:grill-me 记一笔余额页的标题现在会追加币种代码，帮我检查还有哪些分支没想清楚
```

它会围绕这类真实分支提问（下面是形状示意，问题取自上述 diff）：

```
Q1 - 币种取不到时：account.currency 为 nil 时现在只显示"余额"，不报错也不提示。这样可以吗？
推荐：可以，币种缺失只影响副标题，不该阻断记账。

Q2 - 比较基准：币种代码与 defaultCurrencyCode 比较，该值在多账本之间会不会不同？
推荐：先查，这是事实问题。（它会自己去读 RecordCurrencyFormatter 再回来）
```

### 例子（grill-with-docs 值不值得用）

我在仓库里数了一下：`.m/.h/.swift` 里写"账本"的文件有 599 个，写"账套"的只有 1 处注释（`BackupUtil.h:25`），"账簿"为 0。这种"已经基本统一、只剩个别漏网"的情况，写进 `GLOSSARY.md` 是合适的：

```markdown
**账本**：
用户创建的独立记账空间。
_Avoid_: 账套, 账簿
```

反过来，上面 5730677699 那种纯实现细节，用 grill-me 就够，不需要往仓库里写东西。

### 坑

- **每一轮都要你回答**。赶时间或只想要结论时别开。
- **grill-with-docs 会往仓库写文件**。本仓库目前没有 `GLOSSARY.md`、`docs/adr/`（已核对），而团队已有 `doc/` 体系和 `AI_RULES.md` 的文档门禁。写进去之前先想清楚放哪，别和 `doc/项目事实与边界说明初稿.md` 内容重复。
- **ADR 要同时满足三条才值得写**：难逆转、没上下文会让人困惑、确实有过取舍。缺一条就别写。

---

## 二、调试：diagnosing-bugs

核心规则：**还没有一条"能对这个 bug 变红"的命令之前，不许读代码建理论、不许提假设。** 那条命令必须是它已经跑过一次、展示过输出的。

六个阶段：建回路 → 复现并最小化 → 提 3–5 个可证伪假设 → 插桩（一次改一个变量）→ 先写回归测试再修 → 清理。

### 例子：本仓库 MMDI-20220 内存增长，就是这个思路

`doc/MMDI-20220-主工程内存增长与泄漏修复计划.md` 里的做法是：同一段操作脚本重复 1 次、5 次，对比对象数量。修复前 `RecordCombinedInputView`、`RecordDateInputView`、`RecordDateContext` 都是 **0 → 1 → 5**（随次数线性增长，即泄漏）；Xcode Memory Gauge 为 176.6 → 185.5 → 197.7 MiB。

映射到 skill 的概念：

| skill 概念 | 这个案例里对应什么 |
|---|---|
| 回路（那条命令） | 固定操作脚本 × 1/5 次 + Instruments 对象快照 |
| 变红的判据 | 对象数 0 → 1 → 5，随次数增长 |
| 变绿的判据 | 对象数不再随次数增长 |
| 非确定性 bug 要提高复现率 | 重复 5 次比 1 次更容易看出增长 |

用法：

```
/skill:diagnosing-bugs 新增退款页取消后 RecordRefundPageContext 未释放，怎么稳定复现
```

### 坑

- **它会要求先给你看那条已跑过的命令和输出**。如果它直接开始读代码讲原因，打断它："先给我那条会变红的命令"。
- **与你的"不要主动编译"冲突**：回路常常需要 `xcodebuild test`。开始前先说"回路只用静态检查和已有日志，需要编译时问我"。
- **调试日志的标记要叠加**：skill 要求日志带 `[DEBUG-a4f2]` 这样的唯一前缀，你的规则要求带 `// TODO: - msg`。合起来写 `// TODO: - [DEBUG-a4f2] 说明`，一次 grep 都能清掉。
- iOS 真机才复现的问题，它只能退到"最后手段"：给你一个 bash 脚本引导你手动操作并回收输出。

---

## 三、评审：code-review / security-audit

### 差异

| | code-review | security-audit | 本仓库自带的 mymoney-code-review |
|---|---|---|---|
| 看什么 | 一段 diff | 整个代码库或指定子集 | MyMoney 的交叉评审流程 |
| 判据 | 两轴：**规范**（Standards）和**需求**（Spec） | 能否越过信任边界，结论三态 | 仓库自己的评审规则 |
| 输出 | 两份报告并列，不合并 | `findings.json` + `REPORT.md` 等 | 评审报告 |
| 写文件 | 否 | 全量模式下写，默认在仓库外 | — |

### code-review

两轴各派一个 subagent，**结论并列、不合并、不排名**，因为"符合规范但做错了事"和"做对了但破坏约定"是两种不同的失败。规范轴除了读仓库文档，还固定带一份 Fowler 坏味道清单（命名含糊、重复代码、Feature Envy、Data Clumps、基本类型偏执、重复 switch、散弹式修改、发散式变化、投机泛化、消息链、中间人、拒绝继承），这些只是"可能是"，仓库自己的规范优先。

```
review since HEAD~5
```

例：当前分支 `feature/MMDI-19908-Pro`，最近 5 个提交都是 MMDI-19908（`22d64e93fb`…`5730677699`）。需求轴会按提交信息里的 `MMDI-19908` 去找 issue。

**坑**：

- **固定点别选 `origin/develop`**：本地 `origin/develop..HEAD` 有 **579 个提交**（已核对，大概率是本地没 fetch），diff 会巨大。用 `HEAD~5` 或某个具体提交。
- **需求轴需要知道 issue 在哪**。skill 默认 GitHub/GitLab，我们是 Jira。没配置时它会让你先跑 `/setup-matt-pocock-skills`，在 tracker 一项选 **Other** 并描述 Jira（见第五组）。
- **找不到需求就跳过需求轴并标注 "no spec available"**。此时只剩规范轴，**不等于评审通过**。
- **和 `mymoney-code-review` 抢触发**：两者描述都含"review"。要用哪个就在话里点名。
- 只读，不会改代码。

### security-audit

三态结论是它的核心：

| 状态 | 含义 | 能给严重度吗 |
|---|---|---|
| confirmed | 有完整源码证据链 | 能 |
| needs_validation | 差某个具体事实没核实 | **不能** |
| rejected | 被另一个独立 agent 证伪 | — |

"发现者不能自己验证"：每个候选交给全新的 verifier agent 去尝试推翻。默认只回答安全问题，不落盘；明确说"audit / 全量 / 出报告"才跑完整流程。

```
/skill:security-audit 对 MyMoney/Classes/UniversalLink/ 做 scoped 审计，profile 用 quick
```

profile：`quick`（1 波 hunter + 1 次 critic）、`standard`、`deep`。只审子集叫 scoped，范围外一律记 `out_of_scope`，不会记成"已覆盖"。

**我 grep 核对过的线索**（只是线索，没按 skill 流程验证，不等于漏洞结论）：

| 线索 | 位置 |
|---|---|
| WebView 对非 http 链接直接 `openURL:`，只靠服务端下发的黑名单拦 | `MyMoney/Classes/UI/Common/FDWebView.m:308-314` |
| 新窗口请求在非主 frame 时直接 `loadRequest:` | `FDWebView.m:473-479` |
| 剪贴板里的数据被当 URL 打开 | `…/MyMoneyAppDelegate+OpenUrlSchema.m:51-63` |
| 该剪贴板分支在安全锁判断之前执行 | `…/MyMoneyAppDelegate+URLRouter.m:91` 对比 `:133`、`:143` |
| `FDImportMycardPro` 在 Enterprise 和 Pro 两个 plist 里重复声明 | `MyMoney/MyMoneyEnterprise-Info.plist:65`、`MyMoney/MyMoneyPro-Info.plist:72` |
| ATS 全开 | `MyMoney/MyMoney-Info.plist:234`、`MyMoney/MyMoneyEnterprise-Info.plist:220` |

**坑**：

- **源码会被送进模型**。财务代码是否允许，先确认。
- **产物默认写在 `~/security-audit-skill/`（仓库外）**，想放仓库里要显式指定被 git 忽略的目录。
- **单次只能发现重复多次总和的约一半**，这是它自己文档里的数字。
- skill 里的 subagent 角色名（`general`、`research`）在 omp 里要映射成 `task`、`scout`。
- 成本按"账本单元数 + 候选数"线性增长。别一上来全量。

---

## 四、写文档：writing-for-agents / pr / wizard

### writing-for-agents

写或改 skill、`AGENTS.md`、`CLAUDE.md` 时触发。最实用的一条：**少用否定句**。"不要做 X"会把 X 带进上下文，反而更容易被做出来；要写成正向目标（"写单行注释"）。

例：本仓库 `AGENTS.md` 共 202 行、8.9 KB（已核对），其中"不要"出现 14 次，如"不要强行把历史模块改造成统一 MVVM"。可以让它逐条判断：这句是硬护栏（保留，但配上正向目标）还是模型本来就不会做的废话（删）。

```
按 writing-for-agents 审一下仓库根目录的 AGENTS.md，指出哪些"不要…"可以改成正向写法，哪些是废话
```

**坑**：它的建议会让文件变短，但本仓库的 AGENTS.md 是团队共享文件，改之前要和团队对一下，别只在本地改。

### pr

规定 PR/MR 描述只有三段：**Summary**（用最小的图/代码片段）、**Evidence**（前后对比）、**Merge Danger**（能否回滚 + 影响范围一个词）。

例：以 `5730677699` 为题：

````markdown
## Summary

```diff
+ private static func amountSubtitle(for account: SCAccount) -> String {
+     let title = account.isDebtType() ? "欠款" : "余额"
+     guard let code = account.currency?.code, code != defaultCurrencyCode else { return title }
+     return title + " " + code
+ }
```

## Evidence

- **Before:** <截图：外币账户的记一笔页，标题只有"余额">
  **After:** <截图：标题为"余额 USD">

## Merge Danger

**Door:** two-way（纯展示文案，revert 即可）

**Blast Radius:** 记一笔余额页
````

**坑**：Evidence 的截图只能你自己补。没有就留空并写明，不要让它编造"已验证"。

### wizard（重点）

**一句话**：当你有一串**只能人手动做**的步骤（开网页、复制值、粘贴到配置），把它变成一个终端脚本，脚本一步步告诉你该做什么，把你输入的值自动写进配置文件。

**它不是什么**：agent 能自己做的事不用它。它也不会被 agent 跑起来，因为要等人输入。

#### 真实场景：新同事的机器上配置 fastlane 打包后上传 Samba

`Fastfile` 的 `upload_to_samba`（第 524 行起）会用 `SAMBA_USER`、`SAMBA_PASSWORD`、`SAMBA_IP`、`SAMBA_VOLUME`、`SAMBA_PROJECT_NAME` 这五个环境变量拼出 `mount -t smbfs` 的地址，挂载一个 SMB 共享并拷贝 IPA。以前配置靠口头说明："去问运维要账号，填到 `.env` 里"。有了 wizard，这件事变成跑一个脚本。

生成的脚本只有"阶段"部分是新写的（上方的函数库来自 `template.sh`，不改）：

```bash
run_wizard() {
TOTAL_STAGES=3
banner "Samba 上传凭据"

stage "共享地址"
say "fastlane 会 mount 这个共享，把 IPA 拷进去。值可以看 fastlane/.env 里现有的。"
ask SAMBA_IP "服务器 IP："
ask SAMBA_VOLUME "共享卷名（//IP/ 后面第一段）："
ask SAMBA_PROJECT_NAME "项目目录名："

stage "共享账号"
say "这是共享账号，不是你的域账号。"
ask SAMBA_USER "用户名："
ask_secret SAMBA_PASSWORD "密码（输入不回显）："

stage "实测挂载"
say "真挂一次，确认凭据能用。"
mp="$(mktemp -d)"
if mount -t smbfs "//$SAMBA_USER:$SAMBA_PASSWORD@$SAMBA_IP/$SAMBA_VOLUME/$SAMBA_PROJECT_NAME" "$mp" 2>/dev/null; then
  say "✓ 挂载成功"; diskutil unmount force "$mp" >/dev/null 2>&1
else
  warn "挂载失败：密码错、共享名错，或网络不通"
  confirm "仍然写入吗？" || return 1
fi
rmdir "$mp" 2>/dev/null || true

write_env SAMBA_IP "$SAMBA_IP"
write_env SAMBA_VOLUME "$SAMBA_VOLUME"
write_env SAMBA_PROJECT_NAME "$SAMBA_PROJECT_NAME"
write_env SAMBA_USER "$SAMBA_USER"
write_env SAMBA_PASSWORD "$SAMBA_PASSWORD"
finish
}
```

你在终端里看到的是（每个阶段会清屏，只留当前这一步）：

```
▸ Stage 2/3 · 共享账号
  这是共享账号，不是你的域账号。
  用户名： shareuser
  密码（输入不回显）：

▸ Stage 3/3 · 实测挂载
  真挂一次，确认凭据能用。
  ⚠ 挂载失败：密码错、共享名错，或网络不通
  ? 仍然写入吗？ [y/N]
```

结束时 `finish` 会汇总"写了几个值到哪个文件、还有什么要手工补"。

函数库提供的积木：`stage`（分阶段并清屏）、`say/step`（说明）、`open_url`（替你开浏览器）、`ask`（普通输入，重跑时回车保留旧值）、`ask_secret`（隐藏输入）、`write_env`（幂等写 .env，权限 0600）、`set_secret`（写 GitHub Actions secret）、`confirm`（不可逆操作前确认）、`finish`（汇总）。

我实际跑过上面这个脚本：用管道喂入输入，走到第三阶段，因为用的是假密码，挂载失败并停在"仍然写入吗？"，与上面的截图一致。没有验证过"挂载成功"那条路径。

#### 坑

- **`write_env` 默认写当前目录的 `.env`**。而本仓库的 `fastlane/.env` 是**被 git 跟踪的，且里面已有明文 `SAMBA_PASSWORD`**（已核对）。直接让 wizard 写这里，下次 `git add` 就可能把你填的密码提交上去。用 `ENV_FILE=某个未跟踪的路径 ./samba-wizard.sh` 指定位置。
- **agent 不会替你跑它**。它要读你的键盘输入，agent 的 bash 没有交互终端。让 agent 生成后自己在终端跑。
- **一次性用品**：默认是用完即删。要保留成团队的"新机器配置脚本"，才提交进仓库并在 README 里链接。
- **`confirm` 是 y/N 门**，不是安全措施。上面的例子里"仍然写入"会把没验证过的凭据写进文件，按需要改成直接退出。

---

## 五、会话与初始化：retro / handoff / setup-matt-pocock-skills

### retro 和 handoff 的区别

| | retro | handoff |
|---|---|---|
| 做什么 | 复盘**过去**，给出改进 agent 环境的建议 | 把**当前**会话压成一份交接文档 |
| 输出 | 候选改进，按严重度排序 | 一个 markdown，写到 `$TMPDIR`（不进工作区） |
| 读什么 | 会话日志 | 当前对话 |
| 适合 | 一次折腾很久的会话之后 | 上下文快满、要换 agent 继续时 |

**retro** 看七类问题：找文件是否费劲、有没有自动检查能拦住的错、评审规则要不要改、`AGENTS.md` 是否过大、工具调用是否费 token、有没有废话规则、agent 缺哪些信息。它最硬的观点：**机械性违规（固定语法模式、禁用 API）该做成 lint 或 CI，而不是写进规则文档**。会话日志在本机 `~/.omp/agent/sessions/-Desktop-orca-My Money-19908/` 下。

```
/skill:retro 复盘刚才改 CurrencySyncService 的那次会话
```

**handoff** 的规则：引用 spec、ADR、提交、diff 时给路径或链接，不重复内容；密钥、密码、个人信息要脱敏；包含"建议下个 agent 调用的 skill"。

```
/skill:handoff 下个会话继续做 MMDI-19908 的流水页 loading 优化
```

**坑**：两个都是手动触发，agent 不会自己提。retro 给的是环境改进建议，不会改你的代码。handoff 文件落在临时目录，重启后可能丢，要留就自己拷走。

### setup-matt-pocock-skills

每个仓库跑一次，配置其他 skill 假设存在的东西：issue 在哪、triage 标签（只有装了 triage 才问，我们没装，会自动跳过）、术语表和 ADR 放哪。

MyMoney 用 Jira，tracker 一项选 **Other**，描述：

```
Issue 在 jira.sui.work 的 MMDI 项目，key 形如 MMDI-20150。读 issue 用已安装的 jira skill。
没有 PR 请求面，评审只针对本地分支。
```

**坑**：它会往仓库**写文件**：给 `AGENTS.md` 追加 `## Agent skills` 段，新建 `docs/agents/issue-tracker.md` 和 `docs/agents/domain.md`。本仓库的 `AGENTS.md` 是团队共享的，改之前先确认要不要提交。不跑它，code-review 的需求轴就拿不到 issue。

---

## 建议怎么用

下面是我的判断，不是 skill 自带的规则。

| 频率 | skill | 理由 |
|---|---|---|
| 经常 | grill-me、diagnosing-bugs、code-review | 不写仓库，价值直接 |
| 偶尔 | security-audit（quick、scoped）、pr、wizard、handoff、retro | 场景明确时才用 |
| 先别用 | grill-with-docs、setup-matt-pocock-skills | 会改团队共享文件，等想好放哪再说 |

回滚点：`~/.agents/.backup/mattpocock-trim-20261112/`。
