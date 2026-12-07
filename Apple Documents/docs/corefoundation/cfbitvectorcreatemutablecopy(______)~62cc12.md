---
title: "CFBitVectorCreateMutableCopy(_:_:_:)"
path: /documentation/corefoundation/cfbitvectorcreatemutablecopy(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbitvectorcreatemutablecopy(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBitVectorCreateMutableCopy(_:_:_:)

*Function*

Creates a new mutable bit vector from a pre-existing bit vector.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBitVectorCreateMutableCopy(_ allocator: CFAllocator!, _ capacity: CFIndex, _ bv: CFBitVector!) -> CFMutableBitVector!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `capacity`: The maximum number of values that can be contained by the new bit vector. The bit vector starts with the same number of values as `bv` and can grow to this number of values (it can have less).

  Pass `0` to specify that the maximum capacity is not limited. If non-`0`, `capacity` must be large enough to hold all bit values from `bv`.
- `bv`: The bit vector to copy.

## Return Value

A new bit vector holding the same bit values as `bv`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029)

## See Also

### Related Documentation

- [`CFBitVectorSetCount(_:_:)`](cfbitvectorsetcount(____)~094e25.md) — Changes the size of a mutable bit vector.

### Creating a CFMutableBitVector Object

- [`CFBitVectorCreateMutable(_:_:)`](cfbitvectorcreatemutable(____)~e5db4c.md) — Creates a mutable bit vector.
