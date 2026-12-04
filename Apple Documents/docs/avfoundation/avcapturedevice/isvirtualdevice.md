---
title: "isVirtualDevice"
path: /documentation/avfoundation/avcapturedevice/isvirtualdevice
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/isvirtualdevice
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isVirtualDevice

*Instance Property*

A Boolean value that indicates whether the device consists of two or more physical devices.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isVirtualDevice: Bool { get }
```

## Discussion

Examples of virtual devices are:

- The dual camera, which supports seamless switching between wide-angle and telephoto cameras while zooming and generating depth data from the disparities between the points of view of the physical cameras.
- The TrueDepth camera, which generates depth data from disparities between YUV and infrared cameras pointed in the same direction.

## See Also

### Inspecting device characteristics

- [`constituentDevices`](constituentdevices.md) — An array of physical devices that make up a virtual device.
- [`hasMediaType(_:)`](hasmediatype(__)~5516f4.md) — Returns a Boolean value that indicates whether the device captures media of a particular type.
- [`transportType`](transporttype.md) — The transport type of the device.
- [`supportsSessionPreset(_:)`](supportssessionpreset(__)~7fa080.md) — Returns a Boolean value that indicates whether you can use the device with capture session configured with the specified preset.
