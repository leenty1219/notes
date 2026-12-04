---
id: 01M8WWSSQ46ZTQA9XKP39F6NGM
type: lesson
created: 2026-12-03
updated: 2026-12-03
---

magpie gateway runs on 127.0.0.1:3425 (PI_PROVIDER=magpie). sui2-selfbuild (LiteLLM at 172.22.151.244:3030) can inherit wrong specs: GLM-5.3 registered as 1M context / 131072 output but really 128K, giving ContextWindowExceededError. Fixed with magpie model context sui2-selfbuild/GLM-5.3 131072 and magpie model output sui2-selfbuild/GLM-5.3 32768. Diagnose with magpie model spec provider/model against the endpoint error's maximum context length. DeepSeek-V4.1-Flash still has vendor values. magpie usage 30d shows spend. Jev is reached via the typesafe provider (jev-latest).
