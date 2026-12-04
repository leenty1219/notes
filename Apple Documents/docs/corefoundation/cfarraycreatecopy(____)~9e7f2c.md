---
title: "CFArrayCreateCopy(_:_:)"
path: /documentation/corefoundation/cfarraycreatecopy(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfarraycreatecopy(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArrayCreateCopy(_:_:)

*Function*

Creates a new immutable array with the values from another array.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFArrayCreateCopy(_ allocator: CFAllocator!, _ theArray: CFArray!) -> CFArray!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new array and its storage for values. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `theArray`: The array to copy.

## Return Value

A new CFArray object that contains the same values as `theArray`. Ownership follows [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

The pointer values from `theArray` are copied into the new array; the values are also retained by the new array. The count of the new array is the same as `theArray`. The new array uses the same callbacks as `theArray`.

## See Also

### Creating an Array

- [`CFArrayCreate(_:_:_:_:)`](cfarraycreate(________)~9ae819.md) — Creates a new immutable array with the given values.
