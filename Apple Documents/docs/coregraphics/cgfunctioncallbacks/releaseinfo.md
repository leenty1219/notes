---
title: "releaseInfo"
path: /documentation/coregraphics/cgfunctioncallbacks/releaseinfo
url: https://developer.apple.com/documentation/coregraphics/cgfunctioncallbacks/releaseinfo
kind: property
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# releaseInfo

*Instance Property*

If non-`NULL`,the callback used to release the `info` parameterpassed to [`init(info:domainDimension:domain:rangeDimension:range:callbacks:)`](../cgfunction/init(info_domaindimension_domain_rangedimension_range_callbacks_)~4fb06c.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var releaseInfo: CGFunctionReleaseInfoCallback?
```

## See Also

### Instance Properties

- [`evaluate`](evaluate.md) — The callback that evaluates the function.
- [`version`](version.md) — The structure version number. For this structure,the version should be `0`.
