---
title: "CFWriteStreamCreateWithBuffer(_:_:_:)"
path: /documentation/corefoundation/cfwritestreamcreatewithbuffer(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfwritestreamcreatewithbuffer(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFWriteStreamCreateWithBuffer(_:_:_:)

*Function*

Creates a writable stream for a fixed-size block of memory.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFWriteStreamCreateWithBuffer(_ alloc: CFAllocator!, _ buffer: UnsafeMutablePointer<UInt8>!, _ bufferCapacity: CFIndex) -> CFWriteStream!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `buffer`: The memory buffer into which to write data. This buffer must exist for the lifetime of the stream.
- `bufferCapacity`: The size of `buffer` and the maximum number of bytes that can be written.

## Return Value

A new write stream, or `NULL` on failure. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

When `buffer` is filled after writing `bufferCapacity` bytes, the stream is exhausted and its status becomes [`CFStreamStatus.atEnd`](cfstreamstatus/atend.md).

You must open the stream, using [`CFWriteStreamOpen(_:)`](cfwritestreamopen(__)~60b07e.md), before writing to it.

## See Also

### Creating a Write Stream

- [`CFWriteStreamCreateWithAllocatedBuffers(_:_:)`](cfwritestreamcreatewithallocatedbuffers(____)~63ab2a.md) — Creates a writable stream for a growable block of memory.
- [`CFWriteStreamCreateWithFile(_:_:)`](cfwritestreamcreatewithfile(____)~fbd425.md) — Creates a writable stream for a file.
