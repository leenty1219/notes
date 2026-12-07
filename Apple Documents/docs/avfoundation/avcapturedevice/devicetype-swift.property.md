---
title: "deviceType"
path: /documentation/avfoundation/avcapturedevice/devicetype-swift.property
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/devicetype-swift.property
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# deviceType

*Instance Property*

The type of device, such as a built-in microphone or wide-angle camera.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
var deviceType: AVCaptureDevice.DeviceType { get }
```

## Discussion

Use the [`default(_:for:position:)`](default(__for_position_)~a37cce.md) method or the [`AVCaptureDevice.DiscoverySession`](discoverysession.md) class to find capture devices by device type.

## See Also

### Identifying a device

- [`uniqueID`](uniqueid.md) — An identifier that uniquely identifies the device.
- [`modelID`](modelid.md) — A model identifier for the device.
- [`localizedName`](localizedname.md) — A localized device name for display in the user interface.
- [`manufacturer`](manufacturer.md) — A human-readable string for the manufacturer of the device.
- [`AVCaptureDevice.DeviceType`](devicetype-swift.struct.md) — A structure that defines the device types the framework supports.
- [`position`](position-swift.property.md) — The physical position of the capture device hardware.
- [`AVCaptureDevice.Position`](position-swift.enum.md) — Constants that indicate the physical position of a capture device.
