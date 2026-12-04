---
title: "transportControlsSupported"
path: /documentation/avfoundation/avcapturedevice/transportcontrolssupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/transportcontrolssupported
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# transportControlsSupported

*Instance Property*

A Boolean value that indicates whether the device supports transport control commands.

**Availability:** macOS 10.7+

```swift
var transportControlsSupported: Bool { get }
```

## Discussion

For devices with transport controls, such as AVC tape-based camcorders or pro capture devices with RS422 deck control, the value of this property is [`true`](../../swift/true.md). If transport controls aren’t supported, none of the associated transport control methods and properties are available to the device.

This property is key-value observable.

## See Also

### Controlling transport behavior

- [`transportControlsPlaybackMode`](transportcontrolsplaybackmode-swift.property.md) — The current playback mode.
- [`setTransportControlsPlaybackMode(_:speed:)`](settransportcontrolsplaybackmode(__speed_)~af1189.md) — Sets the transport control’s playback mode and speed.
- [`AVCaptureDevice.TransportControlsPlaybackMode`](transportcontrolsplaybackmode-swift.enum.md) — Constants that indicate the transport control’s current mode of playback, if it has one.
- [`transportControlsSpeed`](transportcontrolsspeed-swift.property.md) — The current playback speed.
- [`AVCaptureDevice.TransportControlsSpeed`](transportcontrolsspeed-swift.typealias.md) — A constant that specifies speed of transport controls.
