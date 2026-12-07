---
title: "getCharacters(_:range:)"
path: /documentation/foundation/nsstring/getcharacters(_:range:)
url: https://developer.apple.com/documentation/foundation/nsstring/getcharacters(_:range:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getCharacters(_:range:)

*Instance Method*

Copies characters from a given range in the receiver into a given buffer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getCharacters(_ buffer: UnsafeMutablePointer<unichar>, range: NSRange)
```

## Parameters

- `buffer`: Upon return, contains the characters from the receiver. `buffer` must be large enough to contain the characters in the range `aRange` (`aRange.length*sizeof(unichar)`).
- `range`: The range of characters to retrieve. The range must not exceed the bounds of the receiver.

  > **Important**
>
>  Raises an `NSRangeException` if any part of `aRange` lies beyond the bounds of the receiver.

## Discussion

This method does not add a `NULL` character.

The abstract implementation of this method uses [`character(at:)`](character(at_)~f231e8.md) repeatedly, correctly extracting the characters, though very inefficiently. Subclasses should override it to provide a fast implementation.

You should always use the [`rangeOfComposedCharacterSequence(at:)`](rangeofcomposedcharactersequence(at_)~991c78.md) or [`rangeOfComposedCharacterSequences(for:)`](rangeofcomposedcharactersequences(for_)~4a55a2.md) method to determine character boundaries, so that any surrogate pairs or character clusters are handled correctly.

## See Also

### Getting Characters and Bytes

- [`character(at:)`](character(at_)~f231e8.md) — Returns the character at a given UTF-16 code unit index.
- [`getBytes(_:maxLength:usedLength:encoding:options:range:remaining:)`](getbytes(__maxlength_usedlength_encoding_options_range_remaining_)~86e717.md) — Gets a given range of characters as bytes in a specified encoding.
