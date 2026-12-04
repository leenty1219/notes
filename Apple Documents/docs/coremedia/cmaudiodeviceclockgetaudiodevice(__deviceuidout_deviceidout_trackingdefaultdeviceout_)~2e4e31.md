---
title: "CMAudioDeviceClockGetAudioDevice(_:deviceUIDOut:deviceIDOut:trackingDefaultDeviceOut:)"
path: /documentation/coremedia/cmaudiodeviceclockgetaudiodevice(_:deviceuidout:deviceidout:trackingdefaultdeviceout:)
url: https://developer.apple.com/documentation/coremedia/cmaudiodeviceclockgetaudiodevice(_:deviceuidout:deviceidout:trackingdefaultdeviceout:)
kind: func
module: Core Media
platforms: "macOS 10.8+"
---

# CMAudioDeviceClockGetAudioDevice(_:deviceUIDOut:deviceIDOut:trackingDefaultDeviceOut:)

*Function*

Returns the Core Audio device the clock is tracking.

**Availability:** macOS 10.8+

```swift
func CMAudioDeviceClockGetAudioDevice(_ clock: CMClock, deviceUIDOut: AutoreleasingUnsafeMutablePointer<CFString?>?, deviceIDOut: UnsafeMutablePointer<AudioDeviceID>?, trackingDefaultDeviceOut: UnsafeMutablePointer<DarwinBoolean>?) -> OSStatus
```

## Parameters

- `clock`: The clock from which to retrieve its audio device.
- `deviceUIDOut`: An optional unique device identifier. If you specify a non-`NULL` value, this function returns the `deviceUID` and its associated ID, and sets `trackingDefaultDeviceOut` to `false`.
- `deviceIDOut`: An optional device identifier. If you specify a non-`NULL` value, this function returns a `NULL` UID and the device ID, and sets `trackingDefaultDeviceOut` to `false`.
- `trackingDefaultDeviceOut`: On return, a Boolean value that indicates whether the audio clock tracks the default audio device.

## Return Value

A value that indicates the completion status.

## See Also

### Configuring Audio Clocks

- [`CMAudioDeviceClockSetAudioDeviceUID(_:deviceUID:)`](cmaudiodeviceclocksetaudiodeviceuid(__deviceuid_)~488f30.md) — Changes the Core Audio device the clock is tracking by specifying a new device unique identifier.
- [`CMAudioDeviceClockSetAudioDeviceID(_:deviceID:)`](cmaudiodeviceclocksetaudiodeviceid(__deviceid_)~eb1a8e.md) — Changes the Core Audio device the clock is tracking by specifying a new device identifier.
