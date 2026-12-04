---
title: "isLowLightBoostSupported"
path: /documentation/avfoundation/avcapturedevice/islowlightboostsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/islowlightboostsupported
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isLowLightBoostSupported

*Instance Property*

A Boolean value that indicates whether the capture device supports boosting images in low-light conditions.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isLowLightBoostSupported: Bool { get }
```

## Discussion

You can set the capture device’s [`automaticallyEnablesLowLightBoostWhenAvailable`](automaticallyenableslowlightboostwhenavailable.md) property only if this property is [`true`](../../swift/true.md).

This property is key-value observable.

## See Also

### Configuring low light settings

- [`isLowLightBoostEnabled`](islowlightboostenabled.md) — A Boolean value that indicates whether the capture device’s low light boost feature is in an enabled state.
- [`automaticallyEnablesLowLightBoostWhenAvailable`](automaticallyenableslowlightboostwhenavailable.md) — A Boolean value that indicates whether the capture device automatically switches to low-light boost mode when necessary.
