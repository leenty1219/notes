---
title: "CFAttributedStringCreateMutableCopy(_:_:_:)"
path: /documentation/corefoundation/cfattributedstringcreatemutablecopy(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfattributedstringcreatemutablecopy(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedStringCreateMutableCopy(_:_:_:)

*Function*

Creates a mutable copy of an attributed string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAttributedStringCreateMutableCopy(_ alloc: CFAllocator!, _ maxLength: CFIndex, _ aStr: CFAttributedString!) -> CFMutableAttributedString!
```

## Parameters

- `alloc`: The allocator to be used to allocate memory for the new attributed string. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `maxLength`: The limit on the length of the new attributed string. The string starts empty and can grow to this length (it can be shorter).

  Pass `0` to specify that the maximum length is not limited. If non-`0`, `maxLength` must be greater than or equal to the length of `aStr`.
- `aStr`: The attributed string to copy.

## Return Value

A mutable copy of `aStr`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating a CFMutableAttributedString

- [`CFAttributedStringCreateMutable(_:_:)`](cfattributedstringcreatemutable(____)~fb0bf8.md) — Creates a mutable attributed string.
