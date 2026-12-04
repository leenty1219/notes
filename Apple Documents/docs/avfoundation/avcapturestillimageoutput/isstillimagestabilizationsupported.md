---
title: "isStillImageStabilizationSupported"
path: /documentation/avfoundation/avcapturestillimageoutput/isstillimagestabilizationsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput/isstillimagestabilizationsupported
kind: property
module: AVFoundation
platforms: "iOS 7.0+ (deprecated 10.0), iPadOS 7.0+ (deprecated 10.0), Mac Catalyst 14.0+ (deprecated 13.1)"
---

# isStillImageStabilizationSupported

*Instance Property*

A Boolean value that indicates whether the  still image currently being captured supports still image stabilization.

**Availability:** iOS 7.0+ (deprecated 10.0), iPadOS 7.0+ (deprecated 10.0), Mac Catalyst 14.0+ (deprecated 13.1)

```swift
var isStillImageStabilizationSupported: Bool { get }
```

## Discussion

The  [`automaticallyEnablesStillImageStabilizationWhenAvailable`](automaticallyenablesstillimagestabilizationwhenavailable.md) property can only be set if this property returns [`true`](../../swift/true.md).

The value may change as the session’s [`sessionPreset`](../avcapturesession/sessionpreset.md) or the input device’s [`activeFormat`](../avcapturedevice/activeformat.md) changes.

## See Also

### Getting and setting image stabilization settings

- [`isStillImageStabilizationActive`](isstillimagestabilizationactive.md) — Indicates whether still image stabilization is in use for the current capture. *(deprecated)*
- [`automaticallyEnablesStillImageStabilizationWhenAvailable`](automaticallyenablesstillimagestabilizationwhenavailable.md) — A Boolean value that indicates whether still image stabilization should be automatically enabled. *(deprecated)*
