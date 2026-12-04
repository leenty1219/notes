---
title: "AudioConvertNanosToHostTime(_:)"
path: /documentation/coreaudio/audioconvertnanostohosttime(_:)
url: https://developer.apple.com/documentation/coreaudio/audioconvertnanostohosttime(_:)
kind: func
module: Core Audio
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+"
---

# AudioConvertNanosToHostTime(_:)

*Function*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+

```swift
func AudioConvertNanosToHostTime(_ inNanos: UInt64) -> UInt64
```

## Parameters

- `inNanos`: A UInt64 containing the nanosecond time to convert.

## Return Value

A UInt64 containining the converted nanosecond time.

## Discussion

Convert the given nanosecond time into a host time.

## See Also

### Functions

- [`AudioConvertHostTimeToNanos(_:)`](audioconverthosttimetonanos(__)~68d6df.md)
- [`AudioDeviceCreateIOProcID(_:_:_:_:)`](audiodevicecreateioprocid(________)~0e1f63.md)
- [`AudioDeviceCreateIOProcIDWithBlock(_:_:_:_:)`](audiodevicecreateioprocidwithblock(________)~6d8f7a.md)
- [`AudioDeviceDestroyIOProcID(_:_:)`](audiodevicedestroyioprocid(____)~53ac3e.md)
- [`AudioDeviceGetCurrentTime(_:_:)`](audiodevicegetcurrenttime(____)~1b2f38.md)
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
