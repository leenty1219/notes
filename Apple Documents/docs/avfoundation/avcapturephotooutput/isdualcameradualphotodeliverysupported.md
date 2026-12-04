---
title: "isDualCameraDualPhotoDeliverySupported"
path: /documentation/avfoundation/avcapturephotooutput/isdualcameradualphotodeliverysupported
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/isdualcameradualphotodeliverysupported
kind: property
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 13.0), iPadOS 11.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# isDualCameraDualPhotoDeliverySupported

*Instance Property*

A Boolean value indicating whether the capture output currently supports simultaneous photo capture with both cameras on a dual-camera device.

**Availability:** iOS 11.0+ (deprecated 13.0), iPadOS 11.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
var isDualCameraDualPhotoDeliverySupported: Bool { get }
```

## Discussion

Not all devices and capture formats support dual camera capture. This property’s value can change if the [`sessionPreset`](../avcapturesession/sessionpreset.md) property of the current capture session or the [`activeFormat`](../avcapturedevice/activeformat.md) property of the underlying capture device changes. If a camera or format change causes this property’s value to become [`false`](../../swift/false.md), the [`isDualCameraDualPhotoDeliveryEnabled`](isdualcameradualphotodeliveryenabled.md) property’s value also becomes [`false`](../../swift/false.md).

This property is key-value observable.

## See Also

### Configuring dual camera capture

- [`isDualCameraFusionSupported`](isdualcamerafusionsupported.md) — A Boolean value indicating whether the capture output currently supports automatically combining image data on a dual camera device. *(deprecated)*
- [`isDualCameraDualPhotoDeliveryEnabled`](isdualcameradualphotodeliveryenabled.md) — A Boolean value that specifies whether to configure the capture pipeline for simultaneous photo capture with both cameras on a dual-camera device. *(deprecated)*
