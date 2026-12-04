---
title: "setAudioDeviceID(_:)"
path: /documentation/coremedia/cmclock/setaudiodeviceid(_:)
url: https://developer.apple.com/documentation/coremedia/cmclock/setaudiodeviceid(_:)
kind: method
module: Core Media
platforms: "macOS 10.15+"
---

# setAudioDeviceID(_:)

*Instance Method*

Sets the audio device by using the device identifier.

**Availability:** macOS 10.15+

```swift
func setAudioDeviceID(_ deviceID: AudioDeviceID) throws
```

## Parameters

- `deviceID`: The device identifier.

## See Also

### Getting Time and Devices

- [`anchorTime()`](anchortime().md) — Returns the current time from a clock and the matching time from the clock’s reference clock.
- [`audioDevice()`](audiodevice().md) — Returns the audio device the clock tracks.
- [`setAudioDeviceUID(_:)`](setaudiodeviceuid(__)~5bbdf7.md) — Sets the audio device by using the unique device identifier.
