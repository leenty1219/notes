---
title: "CFBitVectorCreateCopy(_:_:)"
path: /documentation/corefoundation/cfbitvectorcreatecopy(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbitvectorcreatecopy(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBitVectorCreateCopy(_:_:)

*Function*

Creates an immutable bit vector that is a copy of another bit vector.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBitVectorCreateCopy(_ allocator: CFAllocator!, _ bv: CFBitVector!) -> CFBitVector!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new bit vector. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `bv`: The bit vector to copy.

## Return Value

A new bit vector holding the same bit values as `bv`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating a Bit Vector

- [`CFBitVectorCreate(_:_:_:)`](cfbitvectorcreate(______)~6180d8.md) — Creates an immutable bit vector from a block of memory.
