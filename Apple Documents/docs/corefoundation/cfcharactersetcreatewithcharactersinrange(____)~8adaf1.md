---
title: "CFCharacterSetCreateWithCharactersInRange(_:_:)"
path: /documentation/corefoundation/cfcharactersetcreatewithcharactersinrange(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetcreatewithcharactersinrange(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetCreateWithCharactersInRange(_:_:)

*Function*

Creates a new character set with the values from the given range of Unicode characters.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetCreateWithCharactersInRange(_ alloc: CFAllocator!, _ theRange: CFRange) -> CFCharacterSet!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `theRange`: The Unicode range of characters of the new character set. The function accepts the range in 32-bit in the UTF-32 format. The valid character point range is from 0x00000 to 0x10FFFF.

## Return Value

A new character set that contains a contiguous range of Unicode characters. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating Character Sets

- [`CFCharacterSetCreateCopy(_:_:)`](cfcharactersetcreatecopy(____)~22ea0d.md) — Creates a new character set with the values from a given character set.
- [`CFCharacterSetCreateInvertedSet(_:_:)`](cfcharactersetcreateinvertedset(____)~29c178.md) — Creates a new immutable character set that is the invert of the specified character set.
- [`CFCharacterSetCreateWithCharactersInString(_:_:)`](cfcharactersetcreatewithcharactersinstring(____)~2433ac.md) — Creates a new character set with the values in the given string.
- [`CFCharacterSetCreateWithBitmapRepresentation(_:_:)`](cfcharactersetcreatewithbitmaprepresentation(____)~b58499.md) — Creates a new immutable character set with the bitmap representation specified by given data.
