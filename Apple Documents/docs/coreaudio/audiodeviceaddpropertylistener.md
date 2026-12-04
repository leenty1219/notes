---
title: "AudioDeviceAddPropertyListener"
path: /documentation/coreaudio/audiodeviceaddpropertylistener
url: https://developer.apple.com/documentation/coreaudio/audiodeviceaddpropertylistener
kind: func
module: Core Audio
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.6)"
---

# AudioDeviceAddPropertyListener

*Function*

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.6)

```occ
extern OSStatus AudioDeviceAddPropertyListener(AudioDeviceID inDevice, UInt32 inChannel, Boolean isInput, AudioDevicePropertyID inPropertyID, AudioDevicePropertyListenerProc inProc, void *inClientData);
```

## Parameters

- `inDevice`: The AudioDevice with whom to register the listener.
- `inChannel`: The channel of the property to listen to.
- `isInput`: Which section of the AudioDevice to listen to.
- `inPropertyID`: The AudioDevicePropertyID of the property to listen to.
- `inProc`: AudioDevicePropertyListenerProc to call.
- `inClientData`: A pointer to client data that is passed to the listener when it is called.

## Return Value

An OSStatus indicating success or failure.

## Discussion

Registers the given AudioDevicePropertyListenerProc to receive notifications when the given property changes.

Note that the same functionality is provided by AudioObjectAddPropertyListener in conjunction with AudioObjectPropertyListenerProc.

## See Also

### Deprecated Functions

- [`AudioDeviceAddIOProc`](audiodeviceaddioproc.md) *(deprecated)*
- [`AudioDeviceGetProperty`](audiodevicegetproperty.md) *(deprecated)*
- [`AudioDeviceGetPropertyInfo`](audiodevicegetpropertyinfo.md) *(deprecated)*
- [`AudioDeviceRead`](audiodeviceread.md) *(deprecated)*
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
