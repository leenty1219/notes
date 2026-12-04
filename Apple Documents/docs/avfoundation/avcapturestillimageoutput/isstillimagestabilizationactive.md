---
title: "isStillImageStabilizationActive"
path: /documentation/avfoundation/avcapturestillimageoutput/isstillimagestabilizationactive
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput/isstillimagestabilizationactive
kind: property
module: AVFoundation
platforms: "iOS 7.0+ (deprecated 10.0), iPadOS 7.0+ (deprecated 10.0), Mac Catalyst 14.0+ (deprecated 13.1)"
---

# isStillImageStabilizationActive

*Instance Property*

Indicates whether still image stabilization is in use for the current capture.

**Availability:** iOS 7.0+ (deprecated 10.0), iPadOS 7.0+ (deprecated 10.0), Mac Catalyst 14.0+ (deprecated 13.1)

```swift
var isStillImageStabilizationActive: Bool { get }
```

## Discussion

The property returns [`true`](../../swift/true.md) if video stabilization is currently in use; otherwise [`false`](../../swift/false.md).

This property supports key-value observing.

## See Also

### Getting and setting image stabilization settings

- [`automaticallyEnablesStillImageStabilizationWhenAvailable`](automaticallyenablesstillimagestabilizationwhenavailable.md) — A Boolean value that indicates whether still image stabilization should be automatically enabled. *(deprecated)*
- [`isStillImageStabilizationSupported`](isstillimagestabilizationsupported.md) — A Boolean value that indicates whether the  still image currently being captured supports still image stabilization. *(deprecated)*
