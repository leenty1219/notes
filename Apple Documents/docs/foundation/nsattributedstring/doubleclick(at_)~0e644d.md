---
title: "doubleClick(at:)"
path: /documentation/foundation/nsattributedstring/doubleclick(at:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/doubleclick(at:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# doubleClick(at:)

*Instance Method*

Returns the range of characters that form a word (or other linguistic unit) surrounding the specified index, taking language characteristics into account.

**Availability:** macOS 10.0+

```swift
func doubleClick(at location: Int) -> NSRange
```

## Parameters

- `location`: The index in the attributed string.

## Return Value

Returns the range of characters that form a word (or other linguistic unit) surrounding the given index, taking language characteristics into account.

## Discussion

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if `index` lies beyond the end of the receiver’s characters.

## See Also

### Calculating linguistic units

- [`lineBreak(before:within:)`](linebreak(before_within_)~950354.md) — Returns the appropriate line break when the character at the index doesn’t fit on the same line as the character at the beginning of the range.
- [`lineBreakByHyphenating(before:within:)`](linebreakbyhyphenating(before_within_)~bc2733.md) — Returns the index of the closest character before the specified index, and within the specified range, that can fit on a new line by hyphenating.
- [`nextWord(from:forward:)`](nextword(from_forward_)~5eb795.md) — Returns the index of the first character of the word after or before the specified index.
