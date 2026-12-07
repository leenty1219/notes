---
title: "anchorTime()"
path: /documentation/coremedia/cmclock/anchortime()
url: https://developer.apple.com/documentation/coremedia/cmclock/anchortime()
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# anchorTime()

*Instance Method*

Returns the current time from a clock and the matching time from the clock’s reference clock.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func anchorTime() throws -> (anchorTime: CMTime, referenceTime: CMTime)
```

## See Also

### Getting Time and Devices

- [`audioDevice()`](audiodevice().md) — Returns the audio device the clock tracks.
- [`setAudioDeviceID(_:)`](setaudiodeviceid(__)~9e76db.md) — Sets the audio device by using the device identifier.
- [`setAudioDeviceUID(_:)`](setaudiodeviceuid(__)~5bbdf7.md) — Sets the audio device by using the unique device identifier.
