---
title: "AudioStreamGetPropertyInfo"
path: /documentation/coreaudio/audiostreamgetpropertyinfo
url: https://developer.apple.com/documentation/coreaudio/audiostreamgetpropertyinfo
kind: func
module: Core Audio
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.1+ (deprecated 10.6)"
---

# AudioStreamGetPropertyInfo

*Function*

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.1+ (deprecated 10.6)

```occ
extern OSStatus AudioStreamGetPropertyInfo(AudioStreamID inStream, UInt32 inChannel, AudioDevicePropertyID inPropertyID, UInt32 *outSize, Boolean *outWritable);
```

## Parameters

- `inStream`: The AudioStream to query.
- `inChannel`: The channel of the property to query where 0 is the main channel.
- `inPropertyID`: The AudioDevicePropertyID of the property to query.
- `outSize`: A pointer to a UInt32 that receives the size of the property data in bytes on exit. This can be NULL if the size information is not being requested.
- `outWritable`: A pointer to a Boolean that receives indication of whether or not the given property can be set. This can be NULL if the writability is not being requested.

## Return Value

An OSStatus indicating success or failure.

## Discussion

Retrieve information about the given property of an AudioStream.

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
