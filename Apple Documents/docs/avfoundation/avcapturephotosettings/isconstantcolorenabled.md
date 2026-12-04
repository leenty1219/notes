---
title: "isConstantColorEnabled"
path: /documentation/avfoundation/avcapturephotosettings/isconstantcolorenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/isconstantcolorenabled
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# isConstantColorEnabled

*Instance Property*

A Boolean value that indicates whether to capture the photo with constant color.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
var isConstantColorEnabled: Bool { get set }
```

## Discussion

The default value is [`false`](../../swift/false.md). Set the value to [`true`](../../swift/true.md) to capture a constant color photo.

> **Important**
>
>  Attempting to enable constant color capture when a photo output’s [`isConstantColorEnabled`](../avcapturephotooutput/isconstantcolorenabled.md) is [`false`](../../swift/false.md), results in the system throwing an exception.

## See Also

### Configuring constant color

- [`isConstantColorFallbackPhotoDeliveryEnabled`](isconstantcolorfallbackphotodeliveryenabled.md) — A Boolean value that indicates whether to deliver a fallback photo when taking a constant color capture.
