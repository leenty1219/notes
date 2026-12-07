---
title: "CFWriteStreamCreateWithAllocatedBuffers(_:_:)"
path: /documentation/corefoundation/cfwritestreamcreatewithallocatedbuffers(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfwritestreamcreatewithallocatedbuffers(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFWriteStreamCreateWithAllocatedBuffers(_:_:)

*Function*

Creates a writable stream for a growable block of memory.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFWriteStreamCreateWithAllocatedBuffers(_ alloc: CFAllocator!, _ bufferAllocator: CFAllocator!) -> CFWriteStream!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `bufferAllocator`: The allocator to use to allocate memory for the stream’s memory buffers. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.

## Return Value

A new write stream. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

New buffers are allocated using `bufferAllocator` as bytes are written to the stream. At any point, you can recover the bytes thus far written by asking for the property kCFStreamPropertyDataWritten with [`CFWriteStreamCopyProperty(_:_:)`](cfwritestreamcopyproperty(____)~6f234c.md).

You must open the stream, using [`CFWriteStreamOpen(_:)`](cfwritestreamopen(__)~60b07e.md), before writing to it.

## See Also

### Creating a Write Stream

- [`CFWriteStreamCreateWithBuffer(_:_:_:)`](cfwritestreamcreatewithbuffer(______)~919bca.md) — Creates a writable stream for a fixed-size block of memory.
- [`CFWriteStreamCreateWithFile(_:_:)`](cfwritestreamcreatewithfile(____)~fbd425.md) — Creates a writable stream for a file.
