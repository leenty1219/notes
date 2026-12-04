---
title: "CGFunctionCallbacks"
path: /documentation/coregraphics/cgfunctioncallbacks
url: https://developer.apple.com/documentation/coregraphics/cgfunctioncallbacks
kind: struct
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGFunctionCallbacks

*Structure*

A structure that contains callbacks needed by a `CGFunctionRef` object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CGFunctionCallbacks
```

## Topics

### Initializers

- [`init()`](cgfunctioncallbacks/init().md)
- [`init(version:evaluate:releaseInfo:)`](cgfunctioncallbacks/init(version_evaluate_releaseinfo_)~99cbae.md)

### Instance Properties

- [`evaluate`](cgfunctioncallbacks/evaluate.md) — The callback that evaluates the function.
- [`releaseInfo`](cgfunctioncallbacks/releaseinfo.md) — If non-`NULL`,the callback used to release the `info` parameterpassed to [`init(info:domainDimension:domain:rangeDimension:range:callbacks:)`](cgfunction/init(info_domaindimension_domain_rangedimension_range_callbacks_)~4fb06c.md).
- [`version`](cgfunctioncallbacks/version.md) — The structure version number. For this structure,the version should be `0`.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Callbacks

- [`CGFunctionEvaluateCallback`](cgfunctionevaluatecallback.md) — Performs custom operations on the supplied input data to produce output data.
- [`CGFunctionReleaseInfoCallback`](cgfunctionreleaseinfocallback.md) — Performs custom clean-up tasks when Core Graphics deallocates a `CGFunctionRef` object.
