---
title: "position"
path: /documentation/avfoundation/avcapturedevice/position-swift.property
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/position-swift.property
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# position

*Instance Property*

The physical position of the capture device hardware.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
var position: AVCaptureDevice.Position { get }
```

## Discussion

This property value is key-value observable.

## See Also

### Identifying a device

- [`uniqueID`](uniqueid.md) — An identifier that uniquely identifies the device.
- [`modelID`](modelid.md) — A model identifier for the device.
- [`localizedName`](localizedname.md) — A localized device name for display in the user interface.
- [`manufacturer`](manufacturer.md) — A human-readable string for the manufacturer of the device.
- [`deviceType`](devicetype-swift.property.md) — The type of device, such as a built-in microphone or wide-angle camera.
- [`AVCaptureDevice.DeviceType`](devicetype-swift.struct.md) — A structure that defines the device types the framework supports.
- [`AVCaptureDevice.Position`](position-swift.enum.md) — Constants that indicate the physical position of a capture device.
