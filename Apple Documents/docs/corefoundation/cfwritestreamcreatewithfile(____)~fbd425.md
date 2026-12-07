---
title: "CFWriteStreamCreateWithFile(_:_:)"
path: /documentation/corefoundation/cfwritestreamcreatewithfile(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfwritestreamcreatewithfile(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFWriteStreamCreateWithFile(_:_:)

*Function*

Creates a writable stream for a file.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFWriteStreamCreateWithFile(_ alloc: CFAllocator!, _ fileURL: CFURL!) -> CFWriteStream!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `fileURL`: The URL of the file to which to write. The URL must use a file scheme.

## Return Value

The new write stream, or `NULL` on failure. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

The stream overwrites an existing file unless you set the kCFStreamPropertyAppendToFile to kCFBooleanTrue with [`CFWriteStreamSetProperty(_:_:_:)`](cfwritestreamsetproperty(______)~23feb8.md), in which case the stream appends data to the file.

You must open the stream, using [`CFWriteStreamOpen(_:)`](cfwritestreamopen(__)~60b07e.md), before writing to it.

## See Also

### Creating a Write Stream

- [`CFWriteStreamCreateWithAllocatedBuffers(_:_:)`](cfwritestreamcreatewithallocatedbuffers(____)~63ab2a.md) — Creates a writable stream for a growable block of memory.
- [`CFWriteStreamCreateWithBuffer(_:_:_:)`](cfwritestreamcreatewithbuffer(______)~919bca.md) — Creates a writable stream for a fixed-size block of memory.
