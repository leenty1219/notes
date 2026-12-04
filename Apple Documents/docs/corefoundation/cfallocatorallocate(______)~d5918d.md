---
title: "CFAllocatorAllocate(_:_:_:)"
path: /documentation/corefoundation/cfallocatorallocate(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfallocatorallocate(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAllocatorAllocate(_:_:_:)

*Function*

Allocates memory using the specified allocator.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAllocatorAllocate(_ allocator: CFAllocator!, _ size: CFIndex, _ hint: CFOptionFlags) -> UnsafeMutableRawPointer!
```

## Parameters

- `allocator`: The allocator to use to allocate the memory. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `size`: The size of the memory to allocate.
- `hint`: A bitfield containing flags that suggest how memory is to be allocated. `0` indicates no hints. No hints are currently defined, so only `0` should be passed for this value.

## Return Value

A pointer to the newly allocated memory.

## See Also

### Managing Memory with an Allocator

- [`CFAllocatorDeallocate(_:_:)`](cfallocatordeallocate(____)~31035d.md) — Deallocates a block of memory with a given allocator.
- [`CFAllocatorGetPreferredSizeForSize(_:_:_:)`](cfallocatorgetpreferredsizeforsize(______)~122326.md) — Obtains the number of bytes likely to be allocated upon a specific request.
- [`CFAllocatorReallocate(_:_:_:_:)`](cfallocatorreallocate(________)~4895a3.md) — Reallocates memory using the specified allocator.
