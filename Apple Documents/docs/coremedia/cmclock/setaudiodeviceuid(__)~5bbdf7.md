---
title: "setAudioDeviceUID(_:)"
path: /documentation/coremedia/cmclock/setaudiodeviceuid(_:)
url: https://developer.apple.com/documentation/coremedia/cmclock/setaudiodeviceuid(_:)
kind: method
module: Core Media
platforms: "macOS 10.15+"
---

# setAudioDeviceUID(_:)

*Instance Method*

Sets the audio device by using the unique device identifier.

**Availability:** macOS 10.15+

```swift
func setAudioDeviceUID(_ deviceUID: String?) throws
```

## Parameters

- `deviceUID`: The device identifier.

## See Also

### Getting Time and Devices

- [`anchorTime()`](anchortime().md) — Returns the current time from a clock and the matching time from the clock’s reference clock.
- [`audioDevice()`](audiodevice().md) — Returns the audio device the clock tracks.
- [`setAudioDeviceID(_:)`](setaudiodeviceid(__)~9e76db.md) — Sets the audio device by using the device identifier.
