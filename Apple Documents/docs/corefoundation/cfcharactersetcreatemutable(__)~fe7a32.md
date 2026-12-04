---
title: "CFCharacterSetCreateMutable(_:)"
path: /documentation/corefoundation/cfcharactersetcreatemutable(_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetcreatemutable(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetCreateMutable(_:)

*Function*

Creates a new empty mutable character set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetCreateMutable(_ alloc: CFAllocator!) -> CFMutableCharacterSet!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.

## Return Value

A new empty mutable character set. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating a Mutable Character Set

- [`CFCharacterSetCreateMutableCopy(_:_:)`](cfcharactersetcreatemutablecopy(____)~da8e0a.md) — Creates a new mutable character set with the values from another character set.
