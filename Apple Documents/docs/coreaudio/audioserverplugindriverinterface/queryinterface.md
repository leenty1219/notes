---
title: "QueryInterface"
path: /documentation/coreaudio/audioserverplugindriverinterface/queryinterface
url: https://developer.apple.com/documentation/coreaudio/audioserverplugindriverinterface/queryinterface
kind: property
module: Core Audio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# QueryInterface

*Instance Property*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
int (*)(void *, CFUUIDBytes, void **) QueryInterface;
```

## Parameters

- `inDriver`: The CFPlugIn type to query.
- `inUUID`: The UUID of the interface to find.
- `outInterface`: The returned interface or NULL if none was found.

## Return Value

An error code indicating success of failure.

## Discussion

The IUnknown method for interface discovery.
