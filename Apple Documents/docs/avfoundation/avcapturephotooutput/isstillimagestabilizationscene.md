---
title: "isStillImageStabilizationScene"
path: /documentation/avfoundation/avcapturephotooutput/isstillimagestabilizationscene
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/isstillimagestabilizationscene
kind: property
module: AVFoundation
platforms: "iOS 10.0+ (deprecated 13.0), iPadOS 10.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# isStillImageStabilizationScene

*Instance Property*

A Boolean value indicating whether the scene currently being previewed by the camera warrants image stabilization.

**Availability:** iOS 10.0+ (deprecated 13.0), iPadOS 10.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
var isStillImageStabilizationScene: Bool { get }
```

## Discussion

This property’s value changes depending on the scene currently visible to the camera. For example, you might use this property to highlight  controls in your app’s camera UI related to image stabilization, indicating to the user that the scene is dark enough that enabling image stabilization might be desirable.

If the photo capture output’s [`isStillImageStabilizationSupported`](isstillimagestabilizationsupported.md) value is [`false`](../../swift/false.md), this property’s value is always [`false`](../../swift/false.md).

This property supports key-value observing.
