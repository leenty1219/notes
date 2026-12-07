---
title: "nextWord(from:forward:)"
path: /documentation/foundation/nsattributedstring/nextword(from:forward:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/nextword(from:forward:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# nextWord(from:forward:)

*Instance Method*

Returns the index of the first character of the word after or before the specified index.

**Availability:** macOS 10.0+

```swift
func nextWord(from location: Int, forward isForward: Bool) -> Int
```

## Parameters

- `location`: The index in the attribute string.
- `isForward`: [`true`](../../swift/true.md) if the search should be forward, otherwise [`false`](../../swift/false.md).

## Return Value

[`true`](../../swift/true.md) if this is the first character after `index` that begins a word; if `flag` is [`false`](../../swift/false.md), it’s the first character before `index` that begins a word, whether `index` is located within a word or not.

## Discussion

If `index` lies at either end of the string and the search direction would progress past that end, it’s returned unchanged.

This method is intended for moving the insertion point during editing, not for linguistic analysis or parsing of text.

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if `index` lies beyond the end of the receiver’s characters.

## See Also

### Calculating linguistic units

- [`doubleClick(at:)`](doubleclick(at_)~0e644d.md) — Returns the range of characters that form a word (or other linguistic unit) surrounding the specified index, taking language characteristics into account.
- [`lineBreak(before:within:)`](linebreak(before_within_)~950354.md) — Returns the appropriate line break when the character at the index doesn’t fit on the same line as the character at the beginning of the range.
- [`lineBreakByHyphenating(before:within:)`](linebreakbyhyphenating(before_within_)~bc2733.md) — Returns the index of the closest character before the specified index, and within the specified range, that can fit on a new line by hyphenating.
