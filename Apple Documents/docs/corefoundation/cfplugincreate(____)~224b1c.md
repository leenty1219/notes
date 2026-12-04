---
title: "CFPlugInCreate(_:_:)"
path: /documentation/corefoundation/cfplugincreate(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfplugincreate(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPlugInCreate(_:_:)

*Function*

Creates a CFPlugIn given its URL.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPlugInCreate(_ allocator: CFAllocator!, _ plugInURL: CFURL!) -> CFPlugIn!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new plug-in. Pass `NULL` or kCFAllocatorDefault to use the default allocator.
- `plugInURL`: The location of the plug-in.

## Return Value

A new plug-in. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating Plug-ins

- [`CFPlugInInstanceCreate(_:_:_:)`](cfplugininstancecreate(______)~2935a2.md) — Creates a `CFPlugIn` instance of a given type using a given factory.
