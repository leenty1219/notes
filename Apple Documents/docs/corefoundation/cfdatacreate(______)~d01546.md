---
title: "CFDataCreate(_:_:_:)"
path: /documentation/corefoundation/cfdatacreate(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdatacreate(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDataCreate(_:_:_:)

*Function*

Creates an immutable CFData object using data copied from a specified byte buffer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDataCreate(_ allocator: CFAllocator!, _ bytes: UnsafePointer<UInt8>!, _ length: CFIndex) -> CFData!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `bytes`: A pointer to the byte buffer that contains the raw data to be copied into `theData`.
- `length`: The number of bytes in the buffer (`bytes`).

## Return Value

A new CFData object, or `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

You must supply a count of the bytes in the buffer. This function always copies the bytes in the provided buffer into internal storage.

## See Also

### Creating a CFData Object

- [`CFDataCreateCopy(_:_:)`](cfdatacreatecopy(____)~8a44a6.md) — Creates an immutable copy of a CFData object.
- [`CFDataCreateWithBytesNoCopy(_:_:_:_:)`](cfdatacreatewithbytesnocopy(________)~1d304c.md) — Creates an immutable CFData object from an external (client-owned) byte buffer.
