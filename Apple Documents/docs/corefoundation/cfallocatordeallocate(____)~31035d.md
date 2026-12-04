---
title: "CFAllocatorDeallocate(_:_:)"
path: /documentation/corefoundation/cfallocatordeallocate(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfallocatordeallocate(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAllocatorDeallocate(_:_:)

*Function*

Deallocates a block of memory with a given allocator.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAllocatorDeallocate(_ allocator: CFAllocator!, _ ptr: UnsafeMutableRawPointer!)
```

## Parameters

- `allocator`: The allocator that was used to allocate the block of memory pointed to by `ptr`.
- `ptr`: An untyped pointer to a block of memory to deallocate using `allocator`.

## Discussion

If the allocator does not specify a `deallocate` callback function, the memory is not deallocated.

### Special Considerations

You must use the same allocator to deallocate memory as was used to allocate it.

## See Also

### Managing Memory with an Allocator

- [`CFAllocatorAllocate(_:_:_:)`](cfallocatorallocate(______)~d5918d.md) — Allocates memory using the specified allocator.
- [`CFAllocatorGetPreferredSizeForSize(_:_:_:)`](cfallocatorgetpreferredsizeforsize(______)~122326.md) — Obtains the number of bytes likely to be allocated upon a specific request.
- [`CFAllocatorReallocate(_:_:_:_:)`](cfallocatorreallocate(________)~4895a3.md) — Reallocates memory using the specified allocator.
