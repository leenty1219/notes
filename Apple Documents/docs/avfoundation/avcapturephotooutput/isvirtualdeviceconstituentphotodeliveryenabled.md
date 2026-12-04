---
title: "isVirtualDeviceConstituentPhotoDeliveryEnabled"
path: /documentation/avfoundation/avcapturephotooutput/isvirtualdeviceconstituentphotodeliveryenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/isvirtualdeviceconstituentphotodeliveryenabled
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isVirtualDeviceConstituentPhotoDeliveryEnabled

*Instance Property*

A Boolean value that indicates whether the photo output delivers photos from constituent cameras of a virtual device.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isVirtualDeviceConstituentPhotoDeliveryEnabled: Bool { get set }
```

## Discussion

You can only set this value to [`true`](../../swift/true.md) when [`isVirtualDeviceConstituentPhotoDeliverySupported`](isvirtualdeviceconstituentphotodeliverysupported.md) is [`true`](../../swift/true.md).

The default value is [`false`](../../swift/false.md).

> **Important**
>
>  Virtual device constituent photo delivery requires a lengthy reconfiguration of the capture render pipeline, so enable this property prior to starting the capture session.

## See Also

### Configuring virtual device capture

- [`isVirtualDeviceFusionSupported`](isvirtualdevicefusionsupported.md) — A Boolean value that indicates whether the device supports virtual device image fusion.
- [`isVirtualDeviceConstituentPhotoDeliverySupported`](isvirtualdeviceconstituentphotodeliverysupported.md) — A Boolean value that indicates whether the photo output configuration supports delivery of photos from constituent cameras of a virtual device.
