---
title: "AVCaptureDevice.TransportControlsPlaybackMode"
path: /documentation/avfoundation/avcapturedevice/transportcontrolsplaybackmode-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/transportcontrolsplaybackmode-swift.enum
kind: enum
module: AVFoundation
platforms: "macOS 10.7+"
---

# AVCaptureDevice.TransportControlsPlaybackMode

*Enumeration*

Constants that indicate the transport control’s current mode of playback, if it has one.

**Availability:** macOS 10.7+

```swift
enum TransportControlsPlaybackMode
```

## Topics

### Playback modes

- [`AVCaptureDevice.TransportControlsPlaybackMode.notPlaying`](transportcontrolsplaybackmode-swift.enum/notplaying.md) — A value that indicates that the tape transport isn’t threaded through the play head.
- [`AVCaptureDevice.TransportControlsPlaybackMode.playing`](transportcontrolsplaybackmode-swift.enum/playing.md) — A value that indicates that the tape transport is threaded through the play head.

### Initializers

- [`init(rawValue:)`](transportcontrolsplaybackmode-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Controlling transport behavior

- [`transportControlsSupported`](transportcontrolssupported.md) — A Boolean value that indicates whether the device supports transport control commands.
- [`transportControlsPlaybackMode`](transportcontrolsplaybackmode-swift.property.md) — The current playback mode.
- [`setTransportControlsPlaybackMode(_:speed:)`](settransportcontrolsplaybackmode(__speed_)~af1189.md) — Sets the transport control’s playback mode and speed.
- [`transportControlsSpeed`](transportcontrolsspeed-swift.property.md) — The current playback speed.
- [`AVCaptureDevice.TransportControlsSpeed`](transportcontrolsspeed-swift.typealias.md) — A constant that specifies speed of transport controls.
