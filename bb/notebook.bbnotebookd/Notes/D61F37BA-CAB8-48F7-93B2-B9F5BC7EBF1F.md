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



“自定义权限现在被当成"不能改识别结果，直接导入” 这里之前搞错了，自定义权限如果是勾选了部分是可以去匹配的。比如有ab个成员，自定义权限允许访问成员a，服务端导入识别到了成员b，那么是允许去手动匹配到成员a（a当前用户有权限）

 1. 空列表要不要跳过？ --- 要
 2. 每一步必选还是可跳过？ --- 沿用现有的必选规则：账户一定必选，支出分类和收入分类在用户没有新增权限时（canCreate）也是必选，有新增权限时非必选。成员、商家、项目恒非必选（应该和当前是一致的，不一致要提出）
 3. 自定义权限下的选择范围。 选择页里可选的是账本内全部已有资料，还是只含这个用户权限范围内的资料？这决定数据来源是否需要服务端新接口或字段，还是沿用现有选择器。--- 比如用户查询成员，只能查询到自己的权限范围成员，所以范围我们不用过多关注
 4. 自定义权限下 canCreate 是否生效？ 选择页顶部文案现在由 canCreate 决定，是"暂无新增权限"还是"新增如下"。自定义权限是否一律按"不能新增，只能重选"处理？---- 参考上一条，还有疑问继续反馈
 5. 返回行为。 在第 N 步点返回，是回到第 N-1 步，还是直接回到解析结果页？回到解析结果页时，已选内容要保留还是还原？现有的 restoreItemSnapshots 是在单页内还原。--- 这里的逻辑参考当前的下一步
 6. 最后一步的按钮文案。 最后一步是否把"确定"改成"确认导入"，并直接触发导入？现在是先 pop 回来再由 didSureActionHandler 触发。--- 改成"确认导入"，并直接触发导入？
 7. 服务端是否支持。 自定义权限下提交导入时，服务端是否接受这些重选后的映射？confirmImport 现在带的是被修改后的 model。如果服务端对自定义权限有单独的约定，我需要先知道。---- 本轮修改的只是一个UI改动，不涉及服务端数据


 1. 自定义权限下 canCreate 的取值。 我按服务端返回的 data_permission.can_create_* 原样处理，和 .all 一致，不强制按"不能新增"。这样可以吗？--- 对，按服务器返回
 2. 第 6 条的问号。 你写的是"改成'确认导入'，并直接触发导入？"。我按"是"理解：最后一步点确认导入后不 pop 回去，直接调 confirmTask。这个理解对吗？--- 对
 3. 必选项没选完时，中间步骤能不能点"下一步"？ 现有选择页的"确定"在必选项未完成时是置灰的。我按这个沿用：当前步没满足就不能进下一步，非必选步骤随时可以进下一步。--- 对
 4. 只有一步的情况。 如果过滤后只剩一个非空列表，这一步直接显示"确认导入"。解析结果页的按钮也是"下一步"，还是直接显示"确认导入"？我倾向保持"下一步"，因为用户仍然需要进去确认选择。--- 自定义权限，就要引导用户下一步
 5. 全部列表都为空。 这时没有任何步骤，我按直接显示"确认导入"处理，点击后直接导入。--- 对
 我们的交流都是按方便理解，比如按钮文字这些沿用当前，不随意修改



使用‘code-review’对当前git diff进行review。
1.新增/编辑代码必须通过lint规则。
2.代码组织是否合理。
3.命名是否冗余，是否表达清晰。如果没有歧义局部变量/私有变量是否可以缩短。
4.对于非UI代码，是否补充了单元测试。
5.对于关键代码是否补充了相关注释。



{                                                                                                                                                                                                                                                                                      
   "create_time": "1795513294000",                                                                                                                                                                                                                                                      
   "file_name": "微信支付账单.csv",                                                                                                                                                                                                                                                     
   "import_id": "1211005014043111425",                                                                                                                                                                                                                                                  
   "import_num_resp_vo": {                                                                                                                                                                                                                                                              
     "total_num": "0"                                                                                                                                                                                                                                                                   
   },                                                                                                                                                                                                                                                                                   
   "remark": "因记账权限不足，收入分类、支出分类未找到合适匹配项，如需调整，请联系账本管理员",                                                                                                                                                                                          
   "import_record_num": "10",                                                                                                                                                                                                                                                           
   "failure_record_num": "224",                                                                                                                                                                                                                                                         
   "data_permission": {                                                                                                                                                                                                                                                                 
     "can_create_project": true,                                                                                                                                                                                                                                                        
     "rule_config_type": "3",                                                                                                                                                                                                                                                           
     "can_create_member": true,                                                                                                                                                                                                                                                         
     "can_create_merchant": true,                                                                                                                                                                                                                                                       
     "can_create_category": true                                                                                                                                                                                                                                                        
   },                                                                                                                                                                                                                                                                                   
   "recognized_record_num": "224",                                                                                                                                                                                                                                                      
   "id": "1211005014043111425",                                                                                                                                                                                                                                                         
   "user": {                                                                                                                                                                                                                                                                            
     "user_type": "0",                                                                                                                                                                                                                                                                  
     "user_name": "Keen",                                                                                                                                                                                                                                                               
     "nickname": "Keen",                                                                                                                                                                                                                                                                
     "icon": {                                                                                                                                                                                                                                                                          
       "url": "http://cloud.feidee.cn/group1/M00/00/1F/rBaXamly0e-EAEmLAAAAAGma6Oc659.jpg"                                                                                                                                                                                              
     },                                                                                                                                                                                                                                                                                 
     "id": "1045635487798136833"                                                                                                                                                                                                                                                        
   },                                                                                                                                                                                                                                                                                   
   "source_key": "IMP_AI:1211005014043111425",                                                                                                                                                                                                                                          
   "status": "IMPORT_FINISHED",                                                                                                                                                                                                                                                            
   "upload_record_num": "234"                                                                                                                                                                                                                                                           
 }

