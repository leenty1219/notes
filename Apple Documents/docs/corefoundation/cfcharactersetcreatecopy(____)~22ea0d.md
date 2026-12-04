---
title: "CFCharacterSetCreateCopy(_:_:)"
path: /documentation/corefoundation/cfcharactersetcreatecopy(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetcreatecopy(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetCreateCopy(_:_:)

*Function*

Creates a new character set with the values from a given character set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetCreateCopy(_ alloc: CFAllocator!, _ theSet: CFCharacterSet!) -> CFCharacterSet!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `theSet`: The character set to copy.

## Return Value

A new character set that is a copy of `theSet`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

This function tries to compact the backing store where applicable.

## See Also

### Creating Character Sets

- [`CFCharacterSetCreateInvertedSet(_:_:)`](cfcharactersetcreateinvertedset(____)~29c178.md) — Creates a new immutable character set that is the invert of the specified character set.
- [`CFCharacterSetCreateWithCharactersInRange(_:_:)`](cfcharactersetcreatewithcharactersinrange(____)~8adaf1.md) — Creates a new character set with the values from the given range of Unicode characters.
- [`CFCharacterSetCreateWithCharactersInString(_:_:)`](cfcharactersetcreatewithcharactersinstring(____)~2433ac.md) — Creates a new character set with the values in the given string.
- [`CFCharacterSetCreateWithBitmapRepresentation(_:_:)`](cfcharactersetcreatewithbitmaprepresentation(____)~b58499.md) — Creates a new immutable character set with the bitmap representation specified by given data.
