---
title: "DeleteFromStorage"
path: /documentation/coreaudio/audioserverpluginhostinterface/deletefromstorage
url: https://developer.apple.com/documentation/coreaudio/audioserverpluginhostinterface/deletefromstorage
kind: property
module: Core Audio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DeleteFromStorage

*Instance Property*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
int (*)(const struct AudioServerPlugInHostInterface *, const struct __CFString *) DeleteFromStorage;
```

## Parameters

- `inHost`: The AudioServerPlugInHostRef passed to the plug-in at initialization.
- `inKey`: A CFStringRef that contains the name of the key to be deleted. Note that the Host will make sure that the keys for one plug-in do not collide with the keys for other plug-ins.

## Return Value

An OSStatus indicating success or failure.

## Discussion

This method will remove the given key and any associated data from storage.
