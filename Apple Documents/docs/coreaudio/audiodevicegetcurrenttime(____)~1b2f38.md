---
title: "AudioDeviceGetCurrentTime(_:_:)"
path: /documentation/coreaudio/audiodevicegetcurrenttime(_:_:)
url: https://developer.apple.com/documentation/coreaudio/audiodevicegetcurrenttime(_:_:)
kind: func
module: Core Audio
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+"
---

# AudioDeviceGetCurrentTime(_:_:)

*Function*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+

```swift
func AudioDeviceGetCurrentTime(_ inDevice: AudioObjectID, _ outTime: UnsafeMutablePointer<AudioTimeStamp>) -> OSStatus
```

## Parameters

- `inDevice`: The AudioDevice to from which to get the time.
- `outTime`: An AudioTimeStamp into which the current time is put. On entry, the mFlags field specifies which representations to provide. Because not every device supports all time representations, on exit, the mFlags field will indicate what values are actually valid.

## Return Value

An OSStatus indicating success or failure. kAudioHardwareNotRunningError will be returned if the AudioDevice isn’t running.

## Discussion

Retrieves the current time from an AudioDevice. Note that the device has to be running.

## See Also

### Functions

- [`AudioConvertHostTimeToNanos(_:)`](audioconverthosttimetonanos(__)~68d6df.md)
- [`AudioConvertNanosToHostTime(_:)`](audioconvertnanostohosttime(__)~0c0408.md)
- [`AudioDeviceCreateIOProcID(_:_:_:_:)`](audiodevicecreateioprocid(________)~0e1f63.md)
- [`AudioDeviceCreateIOProcIDWithBlock(_:_:_:_:)`](audiodevicecreateioprocidwithblock(________)~6d8f7a.md)
- [`AudioDeviceDestroyIOProcID(_:_:)`](audiodevicedestroyioprocid(____)~53ac3e.md)
- [`AudioDeviceGetNearestStartTime(_:_:_:)`](audiodevicegetneareststarttime(______)~4fde58.md)
- [`AudioDeviceStart(_:_:)`](audiodevicestart(____)~546565.md)
- [`AudioDeviceStartAtTime(_:_:_:_:)`](audiodevicestartattime(________)~de8ed0.md)
- [`AudioDeviceStop(_:_:)`](audiodevicestop(____)~e320a9.md)
- [`AudioDeviceTranslateTime(_:_:_:)`](audiodevicetranslatetime(______)~13f4e6.md)
- [`AudioGetCurrentHostTime()`](audiogetcurrenthosttime().md)
- [`AudioGetHostClockFrequency()`](audiogethostclockfrequency().md)
- [`AudioGetHostClockMinimumTimeDelta()`](audiogethostclockminimumtimedelta().md)
- [`AudioHardwareCreateAggregateDevice(_:_:)`](audiohardwarecreateaggregatedevice(____)~c5e786.md)
- [`AudioHardwareDestroyAggregateDevice(_:)`](audiohardwaredestroyaggregatedevice(__)~5ac147.md)
