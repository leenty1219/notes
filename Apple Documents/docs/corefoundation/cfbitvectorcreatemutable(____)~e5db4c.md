---
title: "CFBitVectorCreateMutable(_:_:)"
path: /documentation/corefoundation/cfbitvectorcreatemutable(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbitvectorcreatemutable(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBitVectorCreateMutable(_:_:)

*Function*

Creates a mutable bit vector.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBitVectorCreateMutable(_ allocator: CFAllocator!, _ capacity: CFIndex) -> CFMutableBitVector!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `capacity`: The maximum number of values that can be contained by the new bit vector. The bit vector starts empty and can grow to this number of values (and it can have less).

  Pass `0` to specify that the maximum capacity is not limited. The value must not be negative.

## Return Value

A new bit vector. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Related Documentation

- [Collections Programming Topics for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFCollections/CFCollections.html#//apple_ref/doc/uid/10000124i)
- [`CFBitVectorSetCount(_:_:)`](cfbitvectorsetcount(____)~094e25.md) — Changes the size of a mutable bit vector.

### Creating a CFMutableBitVector Object

- [`CFBitVectorCreateMutableCopy(_:_:_:)`](cfbitvectorcreatemutablecopy(______)~62cc12.md) — Creates a new mutable bit vector from a pre-existing bit vector.
