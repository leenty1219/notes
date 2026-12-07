---
title: "Release"
path: /documentation/coreaudio/audioserverplugindriverinterface/release
url: https://developer.apple.com/documentation/coreaudio/audioserverplugindriverinterface/release
kind: property
module: Core Audio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# Release

*Instance Property*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
unsigned int (*)(void *) Release;
```

## Parameters

- `inDriver`: The CFPlugIn type to release.

## Return Value

The resulting reference count after the reference has been removed.

## Discussion

The IUnknown method for releasing a reference to a CFPlugIn type.
