---
title: "StopIO"
path: /documentation/coreaudio/audioserverplugindriverinterface/stopio
url: https://developer.apple.com/documentation/coreaudio/audioserverplugindriverinterface/stopio
kind: property
module: Core Audio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# StopIO

*Instance Property*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
int (*)(struct AudioServerPlugInDriverInterface **, unsigned int, unsigned int) StopIO;
```

## Parameters

- `inDriver`: The plug-in that owns the device.
- `inDeviceObjectID`: The device to stop.
- `inClientID`: The ID of the client making the request. This will have been established with the device by a previous call to AddDeviceClient().

## Return Value

An OSStatus indicating success or failure.

## Discussion

Tells the device to stop IO.
