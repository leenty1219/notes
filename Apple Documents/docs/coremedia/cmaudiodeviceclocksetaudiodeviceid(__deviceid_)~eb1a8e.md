---
title: "CMAudioDeviceClockSetAudioDeviceID(_:deviceID:)"
path: /documentation/coremedia/cmaudiodeviceclocksetaudiodeviceid(_:deviceid:)
url: https://developer.apple.com/documentation/coremedia/cmaudiodeviceclocksetaudiodeviceid(_:deviceid:)
kind: func
module: Core Media
platforms: "macOS 10.8+"
---

# CMAudioDeviceClockSetAudioDeviceID(_:deviceID:)

*Function*

Changes the Core Audio device the clock is tracking by specifying a new device identifier.

**Availability:** macOS 10.8+

```swift
func CMAudioDeviceClockSetAudioDeviceID(_ clock: CMClock, deviceID: AudioDeviceID) -> OSStatus
```

## Parameters

- `clock`: The clock to change.
- `deviceID`: The new Core Audio device to track.

## See Also

### Configuring Audio Clocks

- [`CMAudioDeviceClockGetAudioDevice(_:deviceUIDOut:deviceIDOut:trackingDefaultDeviceOut:)`](cmaudiodeviceclockgetaudiodevice(__deviceuidout_deviceidout_trackingdefaultdeviceout_)~2e4e31.md) — Returns the Core Audio device the clock is tracking.
- [`CMAudioDeviceClockSetAudioDeviceUID(_:deviceUID:)`](cmaudiodeviceclocksetaudiodeviceuid(__deviceuid_)~488f30.md) — Changes the Core Audio device the clock is tracking by specifying a new device unique identifier.
