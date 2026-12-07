---
title: "CFAttributedStringCreateWithSubstring(_:_:_:)"
path: /documentation/corefoundation/cfattributedstringcreatewithsubstring(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfattributedstringcreatewithsubstring(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedStringCreateWithSubstring(_:_:_:)

*Function*

Creates a sub-attributed string from the specified range.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAttributedStringCreateWithSubstring(_ alloc: CFAllocator!, _ aStr: CFAttributedString!, _ range: CFRange) -> CFAttributedString!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new attributed string. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `aStr`: The attributed string to copy.
- `range`: The range of the attributed string to copy. `range` must not exceed the bounds of `aStr`.

## Return Value

A new attributed string whose string and attributes are copied from the specified range of the supplied attributed string. Returns `NULL` if there was a problem copying the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating a CFAttributedString

- [`CFAttributedStringCreate(_:_:_:)`](cfattributedstringcreate(______)~571cd3.md) — Creates an attributed string with specified string and attributes.
- [`CFAttributedStringCreateCopy(_:_:)`](cfattributedstringcreatecopy(____)~ff16d4.md) — Creates an immutable copy of an attributed string.
- [`CFAttributedStringGetLength(_:)`](cfattributedstringgetlength(__)~8eba00.md) — Returns the length of the attributed string in characters.
- [`CFAttributedStringGetString(_:)`](cfattributedstringgetstring(__)~0b990d.md) — Returns the string for an attributed string.
