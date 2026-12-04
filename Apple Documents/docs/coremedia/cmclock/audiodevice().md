---
title: "audioDevice()"
path: /documentation/coremedia/cmclock/audiodevice()
url: https://developer.apple.com/documentation/coremedia/cmclock/audiodevice()
kind: method
module: Core Media
platforms: "macOS 10.15+"
---

# audioDevice()

*Instance Method*

Returns the audio device the clock tracks.

**Availability:** macOS 10.15+

```swift
func audioDevice() throws -> (deviceUID: String?, deviceID: AudioDeviceID, trackingDefaultDevice: Bool)
```

## See Also

### Getting Time and Devices

- [`anchorTime()`](anchortime().md) — Returns the current time from a clock and the matching time from the clock’s reference clock.
- [`setAudioDeviceID(_:)`](setaudiodeviceid(__)~9e76db.md) — Sets the audio device by using the device identifier.
- [`setAudioDeviceUID(_:)`](setaudiodeviceuid(__)~5bbdf7.md) — Sets the audio device by using the unique device identifier.
