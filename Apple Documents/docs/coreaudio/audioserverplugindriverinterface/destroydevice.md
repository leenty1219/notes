---
title: "DestroyDevice"
path: /documentation/coreaudio/audioserverplugindriverinterface/destroydevice
url: https://developer.apple.com/documentation/coreaudio/audioserverplugindriverinterface/destroydevice
kind: property
module: Core Audio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DestroyDevice

*Instance Property*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
int (*)(struct AudioServerPlugInDriverInterface **, unsigned int) DestroyDevice;
```

## Parameters

- `inDriver`: The plug-in that owns the device.
- `inDeviceObjectID`: The ID of the device to destroy.

## Return Value

An OSStatus indicating success or failure.

## Discussion

Called to tell the plug-in about to destroy the given device.
