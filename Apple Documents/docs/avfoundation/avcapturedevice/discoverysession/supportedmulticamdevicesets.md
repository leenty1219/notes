---
title: "supportedMultiCamDeviceSets"
path: /documentation/avfoundation/avcapturedevice/discoverysession/supportedmulticamdevicesets
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/discoverysession/supportedmulticamdevicesets
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 2.1+"
---

# supportedMultiCamDeviceSets

*Instance Property*

Sets of capture devices that you can use simultaneously in a multi-camera session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 2.1+

```swift
var supportedMultiCamDeviceSets: [Set<AVCaptureDevice>] { get }
```

## Discussion

You may use multiple cameras as device inputs to an [`AVCaptureMultiCamSession`](../../avcapturemulticamsession.md), as long as one of the supported multi-camera device sets includes the device.

## See Also

### Finding devices

- [`devices`](devices.md) — A list of devices that match the search criteria of the discovery session.
