---
title: "CFAttributedStringCreateCopy(_:_:)"
path: /documentation/corefoundation/cfattributedstringcreatecopy(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfattributedstringcreatecopy(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedStringCreateCopy(_:_:)

*Function*

Creates an immutable copy of an attributed string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAttributedStringCreateCopy(_ alloc: CFAllocator!, _ aStr: CFAttributedString!) -> CFAttributedString!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new attributed string. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `aStr`: The attributed string to copy.

## Return Value

An immutable attributed string with characters and attributes identical to those of `aStr`. Returns `NULL` if there was a problem copying the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating a CFAttributedString

- [`CFAttributedStringCreate(_:_:_:)`](cfattributedstringcreate(______)~571cd3.md) — Creates an attributed string with specified string and attributes.
- [`CFAttributedStringCreateWithSubstring(_:_:_:)`](cfattributedstringcreatewithsubstring(______)~0cd39a.md) — Creates a sub-attributed string from the specified range.
- [`CFAttributedStringGetLength(_:)`](cfattributedstringgetlength(__)~8eba00.md) — Returns the length of the attributed string in characters.
- [`CFAttributedStringGetString(_:)`](cfattributedstringgetstring(__)~0b990d.md) — Returns the string for an attributed string.
