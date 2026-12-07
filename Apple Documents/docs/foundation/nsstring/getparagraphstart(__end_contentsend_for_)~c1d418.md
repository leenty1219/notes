---
title: "getParagraphStart(_:end:contentsEnd:for:)"
path: /documentation/foundation/nsstring/getparagraphstart(_:end:contentsend:for:)
url: https://developer.apple.com/documentation/foundation/nsstring/getparagraphstart(_:end:contentsend:for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getParagraphStart(_:end:contentsEnd:for:)

*Instance Method*

Returns by reference the beginning of the first paragraph and the end of the last paragraph touched by the given range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getParagraphStart(_ startPtr: UnsafeMutablePointer<Int>?, end parEndPtr: UnsafeMutablePointer<Int>?, contentsEnd contentsEndPtr: UnsafeMutablePointer<Int>?, for range: NSRange)
```

## Parameters

- `startPtr`: Upon return, contains the index of the first character of the paragraph containing the beginning of `aRange`. Pass `NULL` if you do not need this value (in which case the work to compute the value isn’t performed).
- `parEndPtr`: Upon return, contains the index of the first character past the terminator of the paragraph containing the end of `aRange`. Pass `NULL` if you do not need this value (in which case the work to compute the value isn’t performed).
- `contentsEndPtr`: Upon return, contains the index of the first character of the terminator of the paragraph containing the end of `aRange`. Pass `NULL` if you do not need this value (in which case the work to compute the value isn’t performed).
- `range`: A range within the receiver. The value must not exceed the bounds of the receiver.

## Discussion

A paragraph is any segment of text delimited by a carriage return (`U+000D`), newline (`U+000A`), or paragraph separator (`U+2029`).

If `aRange` is contained with a single paragraph, of course, the returned indexes all belong to that paragraph. Similar to [`getLineStart(_:end:contentsEnd:for:)`](getlinestart(__end_contentsend_for_)~ca0924.md), you can use the results of this method to construct the ranges for paragraphs.

## See Also

### Determining Line and Paragraph Ranges

- [`getLineStart(_:end:contentsEnd:for:)`](getlinestart(__end_contentsend_for_)~ca0924.md) — Returns by reference the beginning of the first line and the end of the last line touched by the given range.
- [`lineRange(for:)`](linerange(for_)~cd3a8e.md) — Returns the range of characters representing the line or lines containing a given range.
- [`paragraphRange(for:)`](paragraphrange(for_)~e232dd.md) — Returns the range of characters representing the paragraph or paragraphs containing a given range.
