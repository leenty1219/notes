---
title: "AudioDeviceID"
path: /documentation/coreaudio/audiodeviceid
url: https://developer.apple.com/documentation/coreaudio/audiodeviceid
kind: typealias
module: Core Audio
platforms: "Mac Catalyst, macOS"
---

# AudioDeviceID

*Type Alias*

**Availability:** Mac Catalyst, macOS

```swift
typealias AudioDeviceID = AudioObjectID
```

## Discussion

AudioDevice is the base class for all objects that represent an audio device.

AudioDevice is a subclass of AudioObject. AudioDevices normally contain AudioStreams and AudioControls, but may contain other things depending on the kind of AudioDevice (e.g. aggregate devices contain other AudioDevices).

## See Also

### Data Types

- [`AudioClassID`](audioclassid.md)
- [`AudioDeviceIOBlock`](audiodeviceioblock.md)
- [`AudioDeviceIOProc`](audiodeviceioproc.md)
- [`AudioDeviceIOProcID`](audiodeviceioprocid.md)
- [`AudioDevicePropertyID`](audiodevicepropertyid.md)
- [`AudioDevicePropertyListenerProc`](audiodevicepropertylistenerproc.md)
- [`AudioHardwarePropertyID`](audiohardwarepropertyid.md)
- [`AudioHardwarePropertyListenerProc`](audiohardwarepropertylistenerproc.md)
- [`AudioObjectID`](audioobjectid.md)
- [`AudioObjectPropertyElement`](audioobjectpropertyelement.md)
- [`AudioObjectPropertyListenerBlock`](audioobjectpropertylistenerblock.md)
- [`AudioObjectPropertyListenerProc`](audioobjectpropertylistenerproc.md)
- [`AudioObjectPropertyScope`](audioobjectpropertyscope.md)
- [`AudioObjectPropertySelector`](audioobjectpropertyselector.md)
- [`AudioStreamID`](audiostreamid.md)
