---
title: "lineBreakByHyphenating(before:within:)"
path: /documentation/foundation/nsattributedstring/linebreakbyhyphenating(before:within:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/linebreakbyhyphenating(before:within:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# lineBreakByHyphenating(before:within:)

*Instance Method*

Returns the index of the closest character before the specified index, and within the specified range, that can fit on a new line by hyphenating.

**Availability:** macOS 10.0+

```swift
func lineBreakByHyphenating(before location: Int, within aRange: NSRange) -> Int
```

## Parameters

- `location`: The location in the attributed string.
- `aRange`: The range.

## Return Value

Returns the index of the closest character before  `index` within `aRange`, that can be placed on a new line by hyphenating. Returns `NSNotFound` if no line break by hyphenation is possible before `index`.

## Discussion

In other words, during text layout, finds the appropriate line break by hyphenation (the character index at which the hyphen glyph should be inserted) when the character at `index` won’t fit on the same line as the character at the beginning of `aRange`.

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if `index` or any part of `aRange` lies beyond the end of the receiver’s characters.

## See Also

### Calculating linguistic units

- [`doubleClick(at:)`](doubleclick(at_)~0e644d.md) — Returns the range of characters that form a word (or other linguistic unit) surrounding the specified index, taking language characteristics into account.
- [`lineBreak(before:within:)`](linebreak(before_within_)~950354.md) — Returns the appropriate line break when the character at the index doesn’t fit on the same line as the character at the beginning of the range.
- [`nextWord(from:forward:)`](nextword(from_forward_)~5eb795.md) — Returns the index of the first character of the word after or before the specified index.
