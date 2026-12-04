---
title: "CGFunctionReleaseInfoCallback"
path: /documentation/coregraphics/cgfunctionreleaseinfocallback
url: https://developer.apple.com/documentation/coregraphics/cgfunctionreleaseinfocallback
kind: typealias
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGFunctionReleaseInfoCallback

*Type Alias*

Performs custom clean-up tasks when Core Graphics deallocates a `CGFunctionRef` object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CGFunctionReleaseInfoCallback = (UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `info`: The `info` parameter passed to [`init(info:domainDimension:domain:rangeDimension:range:callbacks:)`](cgfunction/init(info_domaindimension_domain_rangedimension_range_callbacks_)~4fb06c.md).

## See Also

### Callbacks

- [`CGFunctionCallbacks`](cgfunctioncallbacks.md) — A structure that contains callbacks needed by a `CGFunctionRef` object.
- [`CGFunctionEvaluateCallback`](cgfunctionevaluatecallback.md) — Performs custom operations on the supplied input data to produce output data.
