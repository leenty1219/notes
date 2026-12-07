---
title: "CFCharacterSetCreateMutableCopy(_:_:)"
path: /documentation/corefoundation/cfcharactersetcreatemutablecopy(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetcreatemutablecopy(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetCreateMutableCopy(_:_:)

*Function*

Creates a new mutable character set with the values from another character set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetCreateMutableCopy(_ alloc: CFAllocator!, _ theSet: CFCharacterSet!) -> CFMutableCharacterSet!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `theSet`: The character set to copy.

## Return Value

A new mutable character set containing the same characters as `theSet`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating a Mutable Character Set

- [`CFCharacterSetCreateMutable(_:)`](cfcharactersetcreatemutable(__)~fe7a32.md) — Creates a new empty mutable character set.
