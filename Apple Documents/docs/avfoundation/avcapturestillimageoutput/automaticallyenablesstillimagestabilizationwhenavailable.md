---
title: "automaticallyEnablesStillImageStabilizationWhenAvailable"
path: /documentation/avfoundation/avcapturestillimageoutput/automaticallyenablesstillimagestabilizationwhenavailable
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput/automaticallyenablesstillimagestabilizationwhenavailable
kind: property
module: AVFoundation
platforms: "iOS 7.0+ (deprecated 10.0), iPadOS 7.0+ (deprecated 10.0), Mac Catalyst 14.0+ (deprecated 13.1)"
---

# automaticallyEnablesStillImageStabilizationWhenAvailable

*Instance Property*

A Boolean value that indicates whether still image stabilization should be automatically enabled.

**Availability:** iOS 7.0+ (deprecated 10.0), iPadOS 7.0+ (deprecated 10.0), Mac Catalyst 14.0+ (deprecated 13.1)

```swift
var automaticallyEnablesStillImageStabilizationWhenAvailable: Bool { get set }
```

## Discussion

If [`isStillImageStabilizationSupported`](isstillimagestabilizationsupported.md) returns [`true`](../../swift/true.md), image stabilization may be applied to reduce blur commonly found in low light photos. When stabilization is enabled, still image captures incur additional latency.

The default value is [`true`](../../swift/true.md) when supported by the input device; otherwise [`false`](../../swift/false.md).

Setting this property throws an exception ([`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md)) if [`isStillImageStabilizationSupported`](isstillimagestabilizationsupported.md) returns [`false`](../../swift/false.md).

## See Also

### Getting and setting image stabilization settings

- [`isStillImageStabilizationActive`](isstillimagestabilizationactive.md) — Indicates whether still image stabilization is in use for the current capture. *(deprecated)*
- [`isStillImageStabilizationSupported`](isstillimagestabilizationsupported.md) — A Boolean value that indicates whether the  still image currently being captured supports still image stabilization. *(deprecated)*
