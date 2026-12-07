---
title: "deviceCurrentTime"
path: /documentation/avfaudio/avaudiorecorder/devicecurrenttime
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorder/devicecurrenttime
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# deviceCurrentTime

*Instance Property*

The time, in seconds, of the host audio device.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
var deviceCurrentTime: TimeInterval { get }
```

## Discussion

Use this property value to schedule audio recording using the [`record(atTime:)`](record(attime_)~d5e621.md) and [`record(atTime:forDuration:)`](record(attime_forduration_)~5fc681.md) methods.

## See Also

### Accessing recorder timing

- [`currentTime`](currenttime.md) — The time, in seconds, since the beginning of the recording.
