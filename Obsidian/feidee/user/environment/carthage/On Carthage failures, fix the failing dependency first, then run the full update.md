---
id: 01M8WWQX8CWCXVCYG61MS4G88D
type: procedure
created: 2026-12-03
updated: 2026-12-03
---

When a full update fails, update and build the known failing dependency (for example smuikit) alone first, then run carthage update --use-xcframeworks --platform iOS. The user pre-authorized reading Carthage and build error logs directly. Simulator support is arm64 only; a prebuilt dependency without arm64 simulator support is a hard block, not something to bypass by excluding arm64. If a build hangs with no CPU or log activity, check the process, kill and rerun.
