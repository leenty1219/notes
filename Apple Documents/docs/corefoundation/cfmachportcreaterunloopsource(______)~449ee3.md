---
title: "CFMachPortCreateRunLoopSource(_:_:_:)"
path: /documentation/corefoundation/cfmachportcreaterunloopsource(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfmachportcreaterunloopsource(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMachPortCreateRunLoopSource(_:_:_:)

*Function*

Creates a CFRunLoopSource object for a CFMachPort object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMachPortCreateRunLoopSource(_ allocator: CFAllocator!, _ port: CFMachPort!, _ order: CFIndex) -> CFRunLoopSource!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `port`: The Mach port for which to create a CFRunLoopSource object.
- `order`: A priority index indicating the order in which run loop sources are processed. `order` is currently ignored by CFMachPort run loop sources. Pass `0` for this value.

## Return Value

The new CFRunLoopSource object for `port`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

The run loop source is not automatically added to a run loop. To add the source to a run loop, use [`CFRunLoopAddSource(_:_:_:)`](cfrunloopaddsource(______)~59c1ff.md).

## See Also

### Configuring a CFMachPort Object

- [`CFMachPortInvalidate(_:)`](cfmachportinvalidate(__)~29f69d.md) — Invalidates a CFMachPort object, stopping it from receiving any more messages.
- [`CFMachPortSetInvalidationCallBack(_:_:)`](cfmachportsetinvalidationcallback(____)~d40062.md) — Sets the callback function invoked when a CFMachPort object is invalidated.
