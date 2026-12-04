---
title: "supportsSessionPreset(_:)"
path: /documentation/avfoundation/avcapturedevice/supportssessionpreset(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/supportssessionpreset(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# supportsSessionPreset(_:)

*Instance Method*

Returns a Boolean value that indicates whether you can use the device with capture session configured with the specified preset.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
func supportsSessionPreset(_ preset: AVCaptureSession.Preset) -> Bool
```

## Parameters

- `preset`: A capture session preset.

## Return Value

[`true`](../../swift/true.md) if you can use the device; otherwise, [`false`](../../swift/false.md).

## See Also

### Inspecting device characteristics

- [`isVirtualDevice`](isvirtualdevice.md) — A Boolean value that indicates whether the device consists of two or more physical devices.
- [`constituentDevices`](constituentdevices.md) — An array of physical devices that make up a virtual device.
- [`hasMediaType(_:)`](hasmediatype(__)~5516f4.md) — Returns a Boolean value that indicates whether the device captures media of a particular type.
- [`transportType`](transporttype.md) — The transport type of the device.
