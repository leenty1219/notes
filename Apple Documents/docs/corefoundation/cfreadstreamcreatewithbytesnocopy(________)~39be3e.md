---
title: "CFReadStreamCreateWithBytesNoCopy(_:_:_:_:)"
path: /documentation/corefoundation/cfreadstreamcreatewithbytesnocopy(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfreadstreamcreatewithbytesnocopy(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFReadStreamCreateWithBytesNoCopy(_:_:_:_:)

*Function*

Creates a readable stream for a block of memory.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFReadStreamCreateWithBytesNoCopy(_ alloc: CFAllocator!, _ bytes: UnsafePointer<UInt8>!, _ length: CFIndex, _ bytesDeallocator: CFAllocator!) -> CFReadStream!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `bytes`: The memory buffer to read. This memory must exist for the lifetime of the new stream.
- `length`: The size of `bytes`.
- `bytesDeallocator`: The allocator to use to deallocate `bytes` when the stream is deallocated. Pass kCFAllocatorNull to prevent the stream from deallocating `bytes`.

## Return Value

The new read stream, or `NULL` on failure. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

You must open the stream, using [`CFReadStreamOpen(_:)`](cfreadstreamopen(__)~157122.md), before reading from it.

## See Also

### Creating a Read Stream

- [`CFReadStreamCreateWithFile(_:_:)`](cfreadstreamcreatewithfile(____)~503c5e.md) — Creates a readable stream for a file.
