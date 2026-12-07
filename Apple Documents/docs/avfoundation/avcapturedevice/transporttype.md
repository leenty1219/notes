---
title: "transportType"
path: /documentation/avfoundation/avcapturedevice/transporttype
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/transporttype
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# transportType

*Instance Property*

The transport type of the device.

**Availability:** macOS 10.7+

```swift
var transportType: Int32 { get }
```

## Discussion

The value of this property represents a capture device’s transport type, such as USB or PCI. The value is an IOKit framework transport type constant (`kIOAudioDeviceTransportType`).

## See Also

### Inspecting device characteristics

- [`isVirtualDevice`](isvirtualdevice.md) — A Boolean value that indicates whether the device consists of two or more physical devices.
- [`constituentDevices`](constituentdevices.md) — An array of physical devices that make up a virtual device.
- [`hasMediaType(_:)`](hasmediatype(__)~5516f4.md) — Returns a Boolean value that indicates whether the device captures media of a particular type.
- [`supportsSessionPreset(_:)`](supportssessionpreset(__)~7fa080.md) — Returns a Boolean value that indicates whether you can use the device with capture session configured with the specified preset.
