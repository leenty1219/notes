---
title: "CMAudioDeviceClockSetAudioDeviceUID(_:deviceUID:)"
path: /documentation/coremedia/cmaudiodeviceclocksetaudiodeviceuid(_:deviceuid:)
url: https://developer.apple.com/documentation/coremedia/cmaudiodeviceclocksetaudiodeviceuid(_:deviceuid:)
kind: func
module: Core Media
platforms: "macOS 10.8+"
---

# CMAudioDeviceClockSetAudioDeviceUID(_:deviceUID:)

*Function*

Changes the Core Audio device the clock is tracking by specifying a new device unique identifier.

**Availability:** macOS 10.8+

```swift
func CMAudioDeviceClockSetAudioDeviceUID(_ clock: CMClock, deviceUID: CFString?) -> OSStatus
```

## Parameters

- `clock`: The clock to change.
- `deviceUID`: The UID of the Core Audio device to track.

## Discussion

Pass `NULL` for `deviceUID` to make the clock track the default device.

## See Also

### Configuring Audio Clocks

- [`CMAudioDeviceClockGetAudioDevice(_:deviceUIDOut:deviceIDOut:trackingDefaultDeviceOut:)`](cmaudiodeviceclockgetaudiodevice(__deviceuidout_deviceidout_trackingdefaultdeviceout_)~2e4e31.md) — Returns the Core Audio device the clock is tracking.
- [`CMAudioDeviceClockSetAudioDeviceID(_:deviceID:)`](cmaudiodeviceclocksetaudiodeviceid(__deviceid_)~eb1a8e.md) — Changes the Core Audio device the clock is tracking by specifying a new device identifier.
