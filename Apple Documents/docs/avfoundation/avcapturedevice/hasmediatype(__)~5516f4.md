---
title: "hasMediaType(_:)"
path: /documentation/avfoundation/avcapturedevice/hasmediatype(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/hasmediatype(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# hasMediaType(_:)

*Instance Method*

Returns a Boolean value that indicates whether the device captures media of a particular type.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
func hasMediaType(_ mediaType: AVMediaType) -> Bool
```

## Parameters

- `mediaType`: A media type, such as [`video`](../avmediatype/video.md), [`audio`](../avmediatype/audio.md), or [`muxed`](../avmediatype/muxed.md).

## Return Value

[`true`](../../swift/true.md) if the device captures media of the specified type; otherwise, [`false`](../../swift/false.md).

## See Also

### Inspecting device characteristics

- [`isVirtualDevice`](isvirtualdevice.md) — A Boolean value that indicates whether the device consists of two or more physical devices.
- [`constituentDevices`](constituentdevices.md) — An array of physical devices that make up a virtual device.
- [`transportType`](transporttype.md) — The transport type of the device.
- [`supportsSessionPreset(_:)`](supportssessionpreset(__)~7fa080.md) — Returns a Boolean value that indicates whether you can use the device with capture session configured with the specified preset.
