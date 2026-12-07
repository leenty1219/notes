---
title: "CFPlugInFactoryFunction"
path: /documentation/corefoundation/cfpluginfactoryfunction
url: https://developer.apple.com/documentation/corefoundation/cfpluginfactoryfunction
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPlugInFactoryFunction

*Type Alias*

Callback function that a plug-in author must implement to create a plug-in instance.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFPlugInFactoryFunction = (CFAllocator?, CFUUID?) -> UnsafeMutableRawPointer?
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the default allocator.
- `typeUUID`: The UUID type to instantiate.

## Discussion

The plug-in author’s implementation of this function is registered with `CFPlugIn` either statically in the plug-in’s information property list, or dynamically. This function is executed as a result of a call to [`CFPlugInInstanceCreate(_:_:_:)`](cfplugininstancecreate(______)~2935a2.md) by the plug-in host.

## See Also

### Callbacks

- [`CFPlugInDynamicRegisterFunction`](cfplugindynamicregisterfunction.md) — A callback which provides a plug-in the opportunity to dynamically register its types with a host.
- [`CFPlugInUnloadFunction`](cfpluginunloadfunction.md) — Callback function that is called, if present, just before a plug-in’s code is unloaded.
