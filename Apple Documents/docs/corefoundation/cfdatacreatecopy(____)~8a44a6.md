---
title: "CFDataCreateCopy(_:_:)"
path: /documentation/corefoundation/cfdatacreatecopy(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdatacreatecopy(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDataCreateCopy(_:_:)

*Function*

Creates an immutable copy of a CFData object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDataCreateCopy(_ allocator: CFAllocator!, _ theData: CFData!) -> CFData!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `theData`: The CFData object to copy.

## Return Value

An immutable copy of `theData`, or `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

The resulting object has the same byte contents as the original object, but it is always immutable. If the specified allocator and the allocator of the original object are the same, and the string is already immutable, this function may simply increment the retain count without making a true copy. To the caller, however, the resulting object is a true immutable copy, except the operation was more efficient.

Use this function when you need to pass a CFData object into another function by value (not reference).

## See Also

### Creating a CFData Object

- [`CFDataCreate(_:_:_:)`](cfdatacreate(______)~d01546.md) — Creates an immutable CFData object using data copied from a specified byte buffer.
- [`CFDataCreateWithBytesNoCopy(_:_:_:_:)`](cfdatacreatewithbytesnocopy(________)~1d304c.md) — Creates an immutable CFData object from an external (client-owned) byte buffer.
