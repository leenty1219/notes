---
title: "PropertiesChanged"
path: /documentation/coreaudio/audioserverpluginhostinterface/propertieschanged
url: https://developer.apple.com/documentation/coreaudio/audioserverpluginhostinterface/propertieschanged
kind: property
module: Core Audio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# PropertiesChanged

*Instance Property*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
int (*)(const struct AudioServerPlugInHostInterface *, unsigned int, unsigned int, const struct AudioObjectPropertyAddress *) PropertiesChanged;
```

## Parameters

- `inHost`: The AudioServerPlugInHostRef passed to the plug-in at initialization.
- `inObjectID`: The AudioObjectID of the object whose state has changed.
- `inNumberAddresses`: The number of elements in the inAddresses array.
- `inAddresses`: An array of AudioObjectPropertyAddresses for the changed properties.

## Return Value

An OSStatus indicating success or failure.

## Discussion

This method informs the Host when the state of an plug-in’s object changes.

Note that for Device objects, this method is only used for state changes that don’t affect IO or the structure of the device.
