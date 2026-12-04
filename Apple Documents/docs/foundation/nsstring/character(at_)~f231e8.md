---
title: "character(at:)"
path: /documentation/foundation/nsstring/character(at:)
url: https://developer.apple.com/documentation/foundation/nsstring/character(at:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# character(at:)

*Instance Method*

Returns the character at a given UTF-16 code unit index.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func character(at index: Int) -> unichar
```

## Parameters

- `index`: The index of the character to retrieve.

  > **Important**
>
>  Raises an `NSRangeException` if `index` lies beyond the end of the receiver.

## Return Value

The character at the array position given by `index`.

## Discussion

You should always use the [`rangeOfComposedCharacterSequence(at:)`](rangeofcomposedcharactersequence(at_)~991c78.md) or [`rangeOfComposedCharacterSequences(for:)`](rangeofcomposedcharactersequences(for_)~4a55a2.md) method to determine character boundaries, so that any surrogate pairs or character clusters are handled correctly.

## See Also

### Getting Characters and Bytes

- [`getCharacters(_:range:)`](getcharacters(__range_)~2e67f0.md) — Copies characters from a given range in the receiver into a given buffer.
- [`getBytes(_:maxLength:usedLength:encoding:options:range:remaining:)`](getbytes(__maxlength_usedlength_encoding_options_range_remaining_)~86e717.md) — Gets a given range of characters as bytes in a specified encoding.
