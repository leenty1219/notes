---
title: "AudioDeviceRead"
path: /documentation/coreaudio/audiodeviceread
url: https://developer.apple.com/documentation/coreaudio/audiodeviceread
kind: func
module: Core Audio
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.1+ (deprecated 10.5)"
---

# AudioDeviceRead

*Function*

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.1+ (deprecated 10.5)

```occ
extern OSStatus AudioDeviceRead(AudioDeviceID inDevice, const AudioTimeStamp *inStartTime, AudioBufferList *outData);
```

## Parameters

- `inDevice`: The AudioDevice to read from.
- `inStartTime`: An AudioTimeStamp indicating the time from which to read the data. In general, the valid range of time (in frames) is from the current time minus the maximum IO buffer size to the current time minus the safety offset.
- `outData`: An AudioBufferList that must be the same size and shape as that returned by kAudioDevicePropertyStreamConfiguration. Further, the AudioBufferList must have been previously registered with the device via kAudioDevicePropertyRegisterBufferList. On exit, the mDataSize fields will be updated with the amount of data read.

## Return Value

An OSStatus indicating success or failure. kAudioHardwareUnsupportedOperationError will be returned if the AudioDevice does not support direct reading.

## Discussion

Read some data from an AudioDevice starting at the given time.

With the advent of aggregate devices, the need for AudioDeviceRead has gone away. Consequently, this function is now deprecated.

## See Also

### Deprecated Functions

- [`AudioDeviceAddIOProc`](audiodeviceaddioproc.md) *(deprecated)*
- [`AudioDeviceAddPropertyListener`](audiodeviceaddpropertylistener.md) *(deprecated)*
- [`AudioDeviceGetProperty`](audiodevicegetproperty.md) *(deprecated)*
- [`AudioDeviceGetPropertyInfo`](audiodevicegetpropertyinfo.md) *(deprecated)*
- [`AudioDeviceRemoveIOProc`](audiodeviceremoveioproc.md) *(deprecated)*
- [`AudioDeviceRemovePropertyListener`](audiodeviceremovepropertylistener.md) *(deprecated)*
- [`AudioDeviceSetProperty`](audiodevicesetproperty.md) *(deprecated)*
- [`AudioHardwareAddPropertyListener`](audiohardwareaddpropertylistener.md) *(deprecated)*
- [`AudioHardwareAddRunLoopSource`](audiohardwareaddrunloopsource.md) *(deprecated)*
- [`AudioHardwareGetProperty`](audiohardwaregetproperty.md) *(deprecated)*
- [`AudioHardwareGetPropertyInfo`](audiohardwaregetpropertyinfo.md) *(deprecated)*
- [`AudioHardwareRemovePropertyListener`](audiohardwareremovepropertylistener.md) *(deprecated)*
- [`AudioHardwareRemoveRunLoopSource`](audiohardwareremoverunloopsource.md) *(deprecated)*
- [`AudioHardwareSetProperty`](audiohardwaresetproperty.md) *(deprecated)*
- [`AudioStreamAddPropertyListener`](audiostreamaddpropertylistener.md) *(deprecated)*
