---
id: 01M8WWQX81SB7A68KHRSV4GSK3
type: rule
created: 2026-12-03
updated: 2026-12-03
---

Put nested types (for example enum StepPosition) in an extension at the end of the file, not inside the class body. Keep names short and drop redundant qualifiers (position, not stepPosition). Omit obvious argument labels with _, for example startCustomSteps(_ model:, _ confirm:). Check the access level of new types. Prefer required parameters with an internal fallback, and pass accountBookID (String) instead of a SCAccountBook object. Avoid code that relies on implicit conventions; make intent explicit.
