---
title: "evaluate"
path: /documentation/coregraphics/cgfunctioncallbacks/evaluate
url: https://developer.apple.com/documentation/coregraphics/cgfunctioncallbacks/evaluate
kind: property
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# evaluate

*Instance Property*

The callback that evaluates the function.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var evaluate: CGFunctionEvaluateCallback?
```

## See Also

### Instance Properties

- [`releaseInfo`](releaseinfo.md) — If non-`NULL`,the callback used to release the `info` parameterpassed to [`init(info:domainDimension:domain:rangeDimension:range:callbacks:)`](../cgfunction/init(info_domaindimension_domain_rangedimension_range_callbacks_)~4fb06c.md).
- [`version`](version.md) — The structure version number. For this structure,the version should be `0`.
