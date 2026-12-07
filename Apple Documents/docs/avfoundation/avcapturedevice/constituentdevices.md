---
title: "constituentDevices"
path: /documentation/avfoundation/avcapturedevice/constituentdevices
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/constituentdevices
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# constituentDevices

*Instance Property*

An array of physical devices that make up a virtual device.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var constituentDevices: [AVCaptureDevice] { get }
```

## Discussion

The value of this property is an empty array when called on a device whose [`isVirtualDevice`](isvirtualdevice.md) property is [`false`](../../swift/false.md).

## See Also

### Inspecting device characteristics

- [`isVirtualDevice`](isvirtualdevice.md) — A Boolean value that indicates whether the device consists of two or more physical devices.
- [`hasMediaType(_:)`](hasmediatype(__)~5516f4.md) — Returns a Boolean value that indicates whether the device captures media of a particular type.
- [`transportType`](transporttype.md) — The transport type of the device.
- [`supportsSessionPreset(_:)`](supportssessionpreset(__)~7fa080.md) — Returns a Boolean value that indicates whether you can use the device with capture session configured with the specified preset.
