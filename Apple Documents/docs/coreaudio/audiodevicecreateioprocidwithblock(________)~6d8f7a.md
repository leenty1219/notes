---
title: "AudioDeviceCreateIOProcIDWithBlock(_:_:_:_:)"
path: /documentation/coreaudio/audiodevicecreateioprocidwithblock(_:_:_:_:)
url: https://developer.apple.com/documentation/coreaudio/audiodevicecreateioprocidwithblock(_:_:_:_:)
kind: func
module: Core Audio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.7+"
---

# AudioDeviceCreateIOProcIDWithBlock(_:_:_:_:)

*Function*

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.7+

```swift
func AudioDeviceCreateIOProcIDWithBlock(_ outIOProcID: UnsafeMutablePointer<AudioDeviceIOProcID?>, _ inDevice: AudioObjectID, _ inDispatchQueue: dispatch_queue_t?, _ inIOBlock: @escaping AudioDeviceIOBlock) -> OSStatus
```

## Parameters

- `outIOProcID`: The newly created AudioDeviceIOProcID.
- `inDevice`: The AudioDevice to register the Block with.
- `inDispatchQueue`: The dispatch queue on which the IOBlock will be dispatched. All IOBlocks are dispatched synchronously. Note that this dispatch queue will be retained until a matching call to AudioDeviceDestroyIOProcID is made. If this value is NULL, then the IOBlock will be directly invoked.
- `inIOBlock`: The AudioDeviceIOBlock to register.  Note that this block will be Block_copy’d and the reference maintained until a matching call to AudioDeviceDestroyIOProcID is made.

## Return Value

An OSStatus indicating success or failure.

## Discussion

Creates an AudioDeviceIOProcID from an AudioDeviceIOBlock

## See Also

### Functions

- [`AudioConvertHostTimeToNanos(_:)`](audioconverthosttimetonanos(__)~68d6df.md)
- [`AudioConvertNanosToHostTime(_:)`](audioconvertnanostohosttime(__)~0c0408.md)
- [`AudioDeviceCreateIOProcID(_:_:_:_:)`](audiodevicecreateioprocid(________)~0e1f63.md)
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
