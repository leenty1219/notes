---
title: "RemoveDeviceClient"
path: /documentation/coreaudio/audioserverplugindriverinterface/removedeviceclient
url: https://developer.apple.com/documentation/coreaudio/audioserverplugindriverinterface/removedeviceclient
kind: property
module: Core Audio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# RemoveDeviceClient

*Instance Property*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
int (*)(struct AudioServerPlugInDriverInterface **, unsigned int, const struct AudioServerPlugInClientInfo *) RemoveDeviceClient;
```

## Parameters

- `inDriver`: The plug-in that owns the device.
- `inDeviceObjectID`: The ID of the device that the client is no longer using.
- `inClientInfo`: A pointer to an AudioServerPlugInClientInfo structure describing the client.

## Return Value

An OSStatus indicating success or failure.

## Discussion

Called to tell the plug-in about a client that is no longer using the device.
