 A. 本次新增代码的问题(建议修改)

 Standards 硬违规
 1. SCImportParseResultController.swift 新增的两行超过 120 字符:
     - hasUnselectedRequiredCategory 的首个 guard,约 L231。
     - if model.ruleConfigType.isRecognitionEditable, let accountList = ...。
 2. 魔法数字:
     - scopeTipView 里的 layoutMargins 取值 16。
     - SCImportAIResultController.swift:143 的 .offset(4)。
 3. SCImportAIResultController.swift:215 渐变色直接写了 "#F1B47E" 和 "#EBA05E",没用现成的 ._eba05e。
 4. SCImportAIFailureController.swift:23-31 在 init 里订阅 $errorMessage,并且先用空 onBack 创建 rootView,再替换。
 5. 新增业务判断缺单测,违反 design-rules.md §1.3:
     - queryHasRestrictedVisibility 的异步路径,包括失败时按"不受限"处理。
     - hasUnselectedRequiredCategory、pendingAccounts、canCreate。
 6. 线程:SCImportTransactionsController.swift:319 在回调里自己 DispatchQueue.main.async。design-rules.md §1.1 要求由 ViewModel 切主线程。

 判断项和异味
 - Feature Envy。 hasUnselectedRequiredCategory、pendingAccounts、canCreate 在 VC 里读 dataPermission 做业务判断,按 design-rules.md §1.2 应下沉到 ViewModel 或 Model。
 - 重复判断。 ruleConfigType.isRecognitionEditable 在同一文件出现至少 4 次。
 - Duplicated Code。 ItemSnapshot 的 init 和 restore 逐字段复制。
 - Repeated Switches。 canCreate(_:permission:) 与 displayName 的判断都按 ResultType 分支。
 - Primitive Obsession。 SCImportAIResultSummary 的条数全是 String,还带 "0" 兜底。
 - SCImportAIResultController.present(...) 同时负责构造 VC、绑定回调和 push。
 - SCPermissionCodeDataImportFeature(10000102)与已有的 SCPermissionCodeDataImport(10000209)名字相近,容易用错。
 - 内存与时序:
     - SCSettingContentViewController.m 的 block 直接用了 self,建议 weak。
     - SCSettingCardTableViewCell.m 在异步回调里才取 topViewController。
     - 权限回调是否在主线程,需要确认。

 安全
 - 低危:queryIsAuthorizedWithCode: 注释写"不读缓存、失败按无权限处理",但底层 tryCacheIfRespondErrorGET 在请求失败时会返回磁盘缓存,与注释不符。这是新增代码引出的问题。

 Spec(Confluence 对照):上一条列出的 5 项(第 1 至第 5 项),加上这几项:
 - 失败数大于 0 且成功数为 0 时,标题与弹窗不一致。
 - 首页终态提示条是否被清除。
 - 重选分类后一级 code 可能为 nil。
 - 范围蔓延:提交 54f7240ee1、c487cebb69、2f41c021c8。

 B. 历史遗留问题(由你确认是否修改)

 1. SCImportTransactionsController.swift 共 937 行,SCImportParseResultController.swift 共 620 行,都超过 lint-swift.md 的 400 行上限。本分支又在里面增加了行数。
 2. SCImportDataUploadingCell.swift:157,160 和 SCDataImportModelV2.swift:164 有 print,不在本次 diff 内。
 3. SCSettingContentViewController.m:1394 有 #if defined(DEBUG) 历史代码。
 4. 权限请求走 tryCacheIfRespondErrorGET,失败时回退磁盘缓存。这是 RESTClient+SCTryCacheWhenNoNetwork.m 的既有行为,会让所有"即时"权限查询在失败时用缓存。
 5. 权限判断依赖 queryPermissionsWithPermissionCode: 的回调线程,既有调用方有的自己切主线程,有的没有。
 6. SCDataImportModelV2.swift 里 SCDataImportParseResultImportNumRespVo 等既有 Codable 模型是否都要兼容字符串型数字。本次只给新增字段加了兼容。

 待你定的优先项

 1. 向后端确认 rule_config_type 各值的含义和缺失时的行为。
 2. 向产品确认:导入明细提示的显示条件、编辑拦截的粒度与文案、消息中心是否在本期范围、失败数大于 0 且成功数为 0 的展示。
 3. A 部分的 Standards 硬违规,按你的规则改动量不大,可以独立处理。






