---
title: "isConstantColorFallbackPhotoDeliveryEnabled"
path: /documentation/avfoundation/avcapturephotosettings/isconstantcolorfallbackphotodeliveryenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/isconstantcolorfallbackphotodeliveryenabled
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# isConstantColorFallbackPhotoDeliveryEnabled

*Instance Property*

A Boolean value that indicates whether to deliver a fallback photo when taking a constant color capture.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
var isConstantColorFallbackPhotoDeliveryEnabled: Bool { get set }
```

## Discussion

The default value is [`false`](../../swift/false.md). Set the value to [`true`](../../swift/true.md) to receive a fallback photo that you can use if the main constant color photo’s confidence level doesn’t meet your requirement.

## See Also

### Configuring constant color

- [`isConstantColorEnabled`](isconstantcolorenabled.md) — A Boolean value that indicates whether to capture the photo with constant color.
