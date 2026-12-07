---
title: "AudioStreamAddPropertyListener"
path: /documentation/coreaudio/audiostreamaddpropertylistener
url: https://developer.apple.com/documentation/coreaudio/audiostreamaddpropertylistener
kind: func
module: Core Audio
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.1+ (deprecated 10.6)"
---

# AudioStreamAddPropertyListener

*Function*

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.1+ (deprecated 10.6)

```occ
extern OSStatus AudioStreamAddPropertyListener(AudioStreamID inStream, UInt32 inChannel, AudioDevicePropertyID inPropertyID, AudioStreamPropertyListenerProc inProc, void *inClientData);
```

## Parameters

- `inStream`: The AudioStream with whom to register the listener.
- `inChannel`: The channel of the property to listen to.
- `inPropertyID`: The AudioDevicePropertyID of the property to listen to.
- `inProc`: AudioStreamPropertyListenerProc to call.
- `inClientData`: A pointer to client data that is passed to the listener when it is called.

## Return Value

An OSStatus indicating success or failure.

## Discussion

Registers the given AudioStreamPropertyListenerProc to receive notifications when the given property changes.

Note that the same functionality is provided by AudioObjectAddPropertyListener in conjunction with AudioObjectPropertyListenerProc.

## See Also

### Deprecated Functions

- [`AudioDeviceAddIOProc`](audiodeviceaddioproc.md) *(deprecated)*
- [`AudioDeviceAddPropertyListener`](audiodeviceaddpropertylistener.md) *(deprecated)*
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
