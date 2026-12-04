---
title: "AudioHardwarePropertyListenerProc"
path: /documentation/coreaudio/audiohardwarepropertylistenerproc
url: https://developer.apple.com/documentation/coreaudio/audiohardwarepropertylistenerproc
kind: typealias
module: Core Audio
platforms: "Mac Catalyst, macOS"
---

# AudioHardwarePropertyListenerProc

*Type Alias*

**Availability:** Mac Catalyst, macOS

```swift
typealias AudioHardwarePropertyListenerProc = (AudioHardwarePropertyID, UnsafeMutableRawPointer?) -> OSStatus
```

## Parameters

- `inPropertyID`: The AudioHardwarePropertyID of the property that changed.
- `inClientData`: A pointer to client data established when the listener proc was registered with the AudioSystemObject.

## Return Value

The return value is currently unused and should always be 0.

## Discussion

Clients register an AudioHardwarePropertyListenerProc with the AudioSystemObject in order to receive notifications when the properties of the object change.

Note that the same functionality is provided by AudioObjectPropertyListenerProc.

## See Also

### Data Types

- [`AudioClassID`](audioclassid.md)
- [`AudioDeviceID`](audiodeviceid.md)
- [`AudioDeviceIOBlock`](audiodeviceioblock.md)
- [`AudioDeviceIOProc`](audiodeviceioproc.md)
- [`AudioDeviceIOProcID`](audiodeviceioprocid.md)
- [`AudioDevicePropertyID`](audiodevicepropertyid.md)
- [`AudioDevicePropertyListenerProc`](audiodevicepropertylistenerproc.md)
- [`AudioHardwarePropertyID`](audiohardwarepropertyid.md)
- [`AudioObjectID`](audioobjectid.md)
- [`AudioObjectPropertyElement`](audioobjectpropertyelement.md)
- [`AudioObjectPropertyListenerBlock`](audioobjectpropertylistenerblock.md)
- [`AudioObjectPropertyListenerProc`](audioobjectpropertylistenerproc.md)
- [`AudioObjectPropertyScope`](audioobjectpropertyscope.md)
- [`AudioObjectPropertySelector`](audioobjectpropertyselector.md)
- [`AudioStreamID`](audiostreamid.md)
