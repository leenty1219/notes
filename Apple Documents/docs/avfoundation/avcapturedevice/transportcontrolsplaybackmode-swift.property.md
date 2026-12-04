---
title: "transportControlsPlaybackMode"
path: /documentation/avfoundation/avcapturedevice/transportcontrolsplaybackmode-swift.property
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/transportcontrolsplaybackmode-swift.property
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# transportControlsPlaybackMode

*Instance Property*

The current playback mode.

**Availability:** macOS 10.7+

```swift
var transportControlsPlaybackMode: AVCaptureDevice.TransportControlsPlaybackMode { get }
```

## Discussion

For devices that support transport control, query this property to discover the current playback mode.

## See Also

### Controlling transport behavior

- [`transportControlsSupported`](transportcontrolssupported.md) — A Boolean value that indicates whether the device supports transport control commands.
- [`setTransportControlsPlaybackMode(_:speed:)`](settransportcontrolsplaybackmode(__speed_)~af1189.md) — Sets the transport control’s playback mode and speed.
- [`AVCaptureDevice.TransportControlsPlaybackMode`](transportcontrolsplaybackmode-swift.enum.md) — Constants that indicate the transport control’s current mode of playback, if it has one.
- [`transportControlsSpeed`](transportcontrolsspeed-swift.property.md) — The current playback speed.
- [`AVCaptureDevice.TransportControlsSpeed`](transportcontrolsspeed-swift.typealias.md) — A constant that specifies speed of transport controls.
