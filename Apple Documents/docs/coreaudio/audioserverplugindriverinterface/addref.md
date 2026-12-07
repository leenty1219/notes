---
title: "AddRef"
path: /documentation/coreaudio/audioserverplugindriverinterface/addref
url: https://developer.apple.com/documentation/coreaudio/audioserverplugindriverinterface/addref
kind: property
module: Core Audio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AddRef

*Instance Property*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
unsigned int (*)(void *) AddRef;
```

## Parameters

- `inDriver`: The CFPlugIn type to retain.

## Return Value

The resulting reference count after the new reference is added.

## Discussion

The IUnknown method for retaining a reference to a CFPlugIn type.
