---
title: "AudioObjectSetPropertyData(_:_:_:_:_:_:)"
path: /documentation/coreaudio/audioobjectsetpropertydata(_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/coreaudio/audioobjectsetpropertydata(_:_:_:_:_:_:)
kind: func
module: Core Audio
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+"
---

# AudioObjectSetPropertyData(_:_:_:_:_:_:)

*Function*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+

```swift
func AudioObjectSetPropertyData(_ inObjectID: AudioObjectID, _ inAddress: UnsafePointer<AudioObjectPropertyAddress>, _ inQualifierDataSize: UInt32, _ inQualifierData: UnsafeRawPointer?, _ inDataSize: UInt32, _ inData: UnsafeRawPointer) -> OSStatus
```

## Parameters

- `inObjectID`: The AudioObject to change.
- `inAddress`: An AudioObjectPropertyAddress indicating which property is being changed.
- `inQualifierDataSize`: A UInt32 indicating the size of the buffer pointed to by inQualifierData. Note that not all properties require qualification, in which case this value will be 0.
- `inQualifierData`: A buffer of data to be used in determining the data of the property being queried. Note that not all properties require qualification, in which case this value will be NULL.
- `inDataSize`: A UInt32 indicating the size of the buffer pointed to by inData.
- `inData`: The buffer containing the data to be used to change the property’s value.

## Return Value

An OSStatus indicating success or failure.

## Discussion

Tells an AudioObject to change the value of the given property using the provided data.

Note that the value of the property should not be considered changed until the HAL has called the listeners as many properties values are changed asynchronously.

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
