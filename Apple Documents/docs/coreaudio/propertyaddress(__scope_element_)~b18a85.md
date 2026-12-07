---
title: "PropertyAddress(_:scope:element:)"
path: /documentation/coreaudio/propertyaddress(_:scope:element:)
url: https://developer.apple.com/documentation/coreaudio/propertyaddress(_:scope:element:)
kind: func
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# PropertyAddress(_:scope:element:)

*Function*

A helper constructor for the AudioObjectPropertyAddress struct.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func PropertyAddress(_ selector: AudioObjectPropertySelector, scope: AudioObjectPropertyScope = kAudioObjectPropertyScopeGlobal, element: AudioObjectPropertyElement = kAudioObjectPropertyElementMain) -> AudioObjectPropertyAddress
```

## Parameters

- `selector`: An AudioObjectPropertySelector four char code that identifies a property
- `scope`: An AudioObjectPropertyScope with a default value of kAudioObjectPropertyScopeGlobal
- `element`: An AudioObjectPropertyElement with a default value of kAudioObjectPropertyElementMain

## Return Value

An AudioObjectPropertyAddress collects these three parts that identify a specific property together in a struct for easy transmission.

## See Also

### Functions

- [`AudioConvertHostTimeToNanos(_:)`](audioconverthosttimetonanos(__)~68d6df.md)
- [`AudioConvertNanosToHostTime(_:)`](audioconvertnanostohosttime(__)~0c0408.md)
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
