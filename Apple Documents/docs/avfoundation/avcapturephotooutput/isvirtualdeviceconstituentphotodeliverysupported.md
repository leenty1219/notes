---
title: "isVirtualDeviceConstituentPhotoDeliverySupported"
path: /documentation/avfoundation/avcapturephotooutput/isvirtualdeviceconstituentphotodeliverysupported
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/isvirtualdeviceconstituentphotodeliverysupported
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isVirtualDeviceConstituentPhotoDeliverySupported

*Instance Property*

A Boolean value that indicates whether the photo output configuration supports delivery of photos from constituent cameras of a virtual device.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isVirtualDeviceConstituentPhotoDeliverySupported: Bool { get }
```

## Discussion

The system only supports virtual device constituent photo delivery for certain capture session presets and capture device formats.

When switching cameras or formats, this property may change. When this property changes from [`true`](../../swift/true.md) to [`false`](../../swift/false.md), [`isVirtualDeviceConstituentPhotoDeliveryEnabled`](isvirtualdeviceconstituentphotodeliveryenabled.md) also reverts to [`false`](../../swift/false.md).

This property is key-value observable.

## See Also

### Configuring virtual device capture

- [`isVirtualDeviceFusionSupported`](isvirtualdevicefusionsupported.md) — A Boolean value that indicates whether the device supports virtual device image fusion.
- [`isVirtualDeviceConstituentPhotoDeliveryEnabled`](isvirtualdeviceconstituentphotodeliveryenabled.md) — A Boolean value that indicates whether the photo output delivers photos from constituent cameras of a virtual device.
