---
title: "AudioDevicePropertyListenerProc"
path: /documentation/coreaudio/audiodevicepropertylistenerproc
url: https://developer.apple.com/documentation/coreaudio/audiodevicepropertylistenerproc
kind: typealias
module: Core Audio
platforms: "Mac Catalyst, macOS"
---

# AudioDevicePropertyListenerProc

*Type Alias*

**Availability:** Mac Catalyst, macOS

```swift
typealias AudioDevicePropertyListenerProc = (AudioDeviceID, UInt32, DarwinBoolean, AudioDevicePropertyID, UnsafeMutableRawPointer?) -> OSStatus
```

## Parameters

- `inDevice`: The AudioDevice whose property has changed.
- `inChannel`: The channel of the property that changed where 0 is the main channel.
- `isInput`: Which section of the AudioDevice changed.
- `inPropertyID`: The AudioDevicePropertyID of the property that changed.
- `inClientData`: A pointer to client data established when the listener proc was registered with the object.

## Return Value

The return value is currently unused and should always be 0.

## Discussion

Clients register an AudioDevicePropertyListenerProc with the AudioDevice object in order to receive notifications when the properties of the object change.

Note that the same functionality is provided by AudioObjectPropertyListenerProc.

## See Also

### Data Types

- [`AudioClassID`](audioclassid.md)
- [`AudioDeviceID`](audiodeviceid.md)
- [`AudioDeviceIOBlock`](audiodeviceioblock.md)
- [`AudioDeviceIOProc`](audiodeviceioproc.md)
- [`AudioDeviceIOProcID`](audiodeviceioprocid.md)
- [`AudioDevicePropertyID`](audiodevicepropertyid.md)
- [`AudioHardwarePropertyID`](audiohardwarepropertyid.md)
- [`AudioHardwarePropertyListenerProc`](audiohardwarepropertylistenerproc.md)
- [`AudioObjectID`](audioobjectid.md)
- [`AudioObjectPropertyElement`](audioobjectpropertyelement.md)
- [`AudioObjectPropertyListenerBlock`](audioobjectpropertylistenerblock.md)
- [`AudioObjectPropertyListenerProc`](audioobjectpropertylistenerproc.md)
- [`AudioObjectPropertyScope`](audioobjectpropertyscope.md)
- [`AudioObjectPropertySelector`](audioobjectpropertyselector.md)
- [`AudioStreamID`](audiostreamid.md)
