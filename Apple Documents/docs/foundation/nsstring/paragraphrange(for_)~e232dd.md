---
title: "paragraphRange(for:)"
path: /documentation/foundation/nsstring/paragraphrange(for:)
url: https://developer.apple.com/documentation/foundation/nsstring/paragraphrange(for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# paragraphRange(for:)

*Instance Method*

Returns the range of characters representing the paragraph or paragraphs containing a given range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func paragraphRange(for range: NSRange) -> NSRange
```

## Parameters

- `range`: A range within the receiver. The range must not exceed the bounds of the receiver.

## Return Value

The range of characters representing the paragraph or paragraphs containing `aRange`, including the paragraph termination characters.

## Discussion

A paragraph is any segment of text delimited by a carriage return (`U+000D`), newline (`U+000A`), or paragraph separator (`U+2029`).

## See Also

### Determining Line and Paragraph Ranges

- [`getLineStart(_:end:contentsEnd:for:)`](getlinestart(__end_contentsend_for_)~ca0924.md) — Returns by reference the beginning of the first line and the end of the last line touched by the given range.
- [`lineRange(for:)`](linerange(for_)~cd3a8e.md) — Returns the range of characters representing the line or lines containing a given range.
- [`getParagraphStart(_:end:contentsEnd:for:)`](getparagraphstart(__end_contentsend_for_)~c1d418.md) — Returns by reference the beginning of the first paragraph and the end of the last paragraph touched by the given range.
