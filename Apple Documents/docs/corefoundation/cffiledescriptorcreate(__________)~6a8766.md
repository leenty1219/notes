---
title: "CFFileDescriptorCreate(_:_:_:_:_:)"
path: /documentation/corefoundation/cffiledescriptorcreate(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cffiledescriptorcreate(_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFFileDescriptorCreate(_:_:_:_:_:)

*Function*

Creates a new CFFileDescriptor.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFFileDescriptorCreate(_ allocator: CFAllocator!, _ fd: CFFileDescriptorNativeDescriptor, _ closeOnInvalidate: Bool, _ callout: CFFileDescriptorCallBack!, _ context: UnsafePointer<CFFileDescriptorContext>!) -> CFFileDescriptor!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new file descriptor object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `fd`: The file descriptor for the new CFFileDescriptor.
- `closeOnInvalidate`: `true` if the new CFFileDescriptor should close `fd` when it is invalidated, otherwise `false`.
- `callout`: The CFFileDescriptorCallBack for the new CFFileDescriptor.
- `context`: Contextual information for the new CFFileDescriptor.

## Return Value

A new CFFileDescriptor or `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Related Documentation

- [`CFFileDescriptorGetContext(_:_:)`](cffiledescriptorgetcontext(____)~a69e34.md) — Gets the context for a given CFFileDescriptor.
- [`CFFileDescriptorInvalidate(_:)`](cffiledescriptorinvalidate(__)~210b39.md) — Invalidates a CFFileDescriptor object.
