---
title: "AudioHardwareRemoveRunLoopSource"
path: /documentation/coreaudio/audiohardwareremoverunloopsource
url: https://developer.apple.com/documentation/coreaudio/audiohardwareremoverunloopsource
kind: func
module: Core Audio
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.3+ (deprecated 10.7)"
---

# AudioHardwareRemoveRunLoopSource

*Function*

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.3+ (deprecated 10.7)

```occ
extern OSStatus AudioHardwareRemoveRunLoopSource(CFRunLoopSourceRef inRunLoopSource);
```

## Parameters

- `inRunLoopSource`: The CFRunLoopSource to remove.

## Return Value

An OSStatus indicating success or failure.

## Discussion

Remove the given CFRunLoopSource from the the HAL’s notification CFRunLoop.

The CFRunLoop the HAL uses for notifications is specified by kAudioHardwarePropertyRunLoop. Usage of the HAL’s notification run loop is deprecated. Please use libdispatch instead.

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
- [`AudioHardwareSetProperty`](audiohardwaresetproperty.md) *(deprecated)*
- [`AudioStreamAddPropertyListener`](audiostreamaddpropertylistener.md) *(deprecated)*
