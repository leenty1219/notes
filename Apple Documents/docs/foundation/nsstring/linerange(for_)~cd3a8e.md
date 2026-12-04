---
title: "lineRange(for:)"
path: /documentation/foundation/nsstring/linerange(for:)
url: https://developer.apple.com/documentation/foundation/nsstring/linerange(for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# lineRange(for:)

*Instance Method*

Returns the range of characters representing the line or lines containing a given range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func lineRange(for range: NSRange) -> NSRange
```

## Parameters

- `range`: A range within the receiver. The value must not exceed the bounds of the receiver.

## Return Value

The range of characters representing the line or lines containing `aRange`, including the line termination characters. See [`getLineStart(_:end:contentsEnd:for:)`](getlinestart(__end_contentsend_for_)~ca0924.md) for a discussion of line terminators.

## See Also

### Related Documentation

- [`substring(with:)`](substring(with_)~f2ef37.md) — Returns a string object containing the characters of the receiver that lie within a given range.

### Determining Line and Paragraph Ranges

- [`getLineStart(_:end:contentsEnd:for:)`](getlinestart(__end_contentsend_for_)~ca0924.md) — Returns by reference the beginning of the first line and the end of the last line touched by the given range.
- [`getParagraphStart(_:end:contentsEnd:for:)`](getparagraphstart(__end_contentsend_for_)~c1d418.md) — Returns by reference the beginning of the first paragraph and the end of the last paragraph touched by the given range.
- [`paragraphRange(for:)`](paragraphrange(for_)~e232dd.md) — Returns the range of characters representing the paragraph or paragraphs containing a given range.
