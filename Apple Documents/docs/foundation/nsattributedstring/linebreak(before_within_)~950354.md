---
title: "lineBreak(before:within:)"
path: /documentation/foundation/nsattributedstring/linebreak(before:within:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/linebreak(before:within:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# lineBreak(before:within:)

*Instance Method*

Returns the appropriate line break when the character at the index doesn’t fit on the same line as the character at the beginning of the range.

**Availability:** macOS 10.0+

```swift
func lineBreak(before location: Int, within aRange: NSRange) -> Int
```

## Parameters

- `location`: The index in the attributed string.
- `aRange`: The range.

## Return Value

 Returns the index of the closest character before `index` within `aRange`, that can be placed on a new line when laying out text. Returns `NSNotFound` if no line break is possible before `index`.

## Discussion

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if `index` or any part of `aRange` lies beyond the end of the receiver’s characters.

## See Also

### Calculating linguistic units

- [`doubleClick(at:)`](doubleclick(at_)~0e644d.md) — Returns the range of characters that form a word (or other linguistic unit) surrounding the specified index, taking language characteristics into account.
- [`lineBreakByHyphenating(before:within:)`](linebreakbyhyphenating(before_within_)~bc2733.md) — Returns the index of the closest character before the specified index, and within the specified range, that can fit on a new line by hyphenating.
- [`nextWord(from:forward:)`](nextword(from_forward_)~5eb795.md) — Returns the index of the first character of the word after or before the specified index.
