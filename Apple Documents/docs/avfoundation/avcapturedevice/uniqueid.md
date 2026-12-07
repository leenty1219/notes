---
title: "uniqueID"
path: /documentation/avfoundation/avcapturedevice/uniqueid
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/uniqueid
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# uniqueID

*Instance Property*

An identifier that uniquely identifies the device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
var uniqueID: String { get }
```

## Discussion

Capture devices have a unique identifier that persists on one system across device connections and disconnections, application restarts, and reboots of the system itself. You can store the value returned by this property to recall or track the status of a specific device in the future.

## See Also

### Identifying a device

- [`modelID`](modelid.md) — A model identifier for the device.
- [`localizedName`](localizedname.md) — A localized device name for display in the user interface.
- [`manufacturer`](manufacturer.md) — A human-readable string for the manufacturer of the device.
- [`deviceType`](devicetype-swift.property.md) — The type of device, such as a built-in microphone or wide-angle camera.
- [`AVCaptureDevice.DeviceType`](devicetype-swift.struct.md) — A structure that defines the device types the framework supports.
- [`position`](position-swift.property.md) — The physical position of the capture device hardware.
- [`AVCaptureDevice.Position`](position-swift.enum.md) — Constants that indicate the physical position of a capture device.
