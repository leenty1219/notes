---
title: "CFAttributedStringCreateMutable(_:_:)"
path: /documentation/corefoundation/cfattributedstringcreatemutable(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfattributedstringcreatemutable(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedStringCreateMutable(_:_:)

*Function*

Creates a mutable attributed string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAttributedStringCreateMutable(_ alloc: CFAllocator!, _ maxLength: CFIndex) -> CFMutableAttributedString!
```

## Parameters

- `alloc`: An allocator to be used to allocate memory for the new attributed string. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `maxLength`: The limit on the length of the new attributed string. The string starts empty and can grow to this length (it can be shorter).

  Pass `0` to specify that the maximum length is not limited. The value must not be negative.

## Return Value

A new mutable attributed string. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating a CFMutableAttributedString

- [`CFAttributedStringCreateMutableCopy(_:_:_:)`](cfattributedstringcreatemutablecopy(______)~12a90b.md) — Creates a mutable copy of an attributed string.
