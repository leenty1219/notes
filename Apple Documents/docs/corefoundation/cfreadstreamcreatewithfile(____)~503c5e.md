---
title: "CFReadStreamCreateWithFile(_:_:)"
path: /documentation/corefoundation/cfreadstreamcreatewithfile(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfreadstreamcreatewithfile(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFReadStreamCreateWithFile(_:_:)

*Function*

Creates a readable stream for a file.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFReadStreamCreateWithFile(_ alloc: CFAllocator!, _ fileURL: CFURL!) -> CFReadStream!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `fileURL`: The URL of the file to read. The URL must use the file scheme.

## Return Value

The new readable stream object, or `NULL` on failure. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

You must open the stream, using [`CFReadStreamOpen(_:)`](cfreadstreamopen(__)~157122.md), before reading from it.

## See Also

### Creating a Read Stream

- [`CFReadStreamCreateWithBytesNoCopy(_:_:_:_:)`](cfreadstreamcreatewithbytesnocopy(________)~39be3e.md) — Creates a readable stream for a block of memory.
