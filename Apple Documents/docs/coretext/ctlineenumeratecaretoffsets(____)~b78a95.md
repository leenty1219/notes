---
title: "CTLineEnumerateCaretOffsets(_:_:)"
path: /documentation/coretext/ctlineenumeratecaretoffsets(_:_:)
url: https://developer.apple.com/documentation/coretext/ctlineenumeratecaretoffsets(_:_:)
kind: func
module: Core Text
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTLineEnumerateCaretOffsets(_:_:)

*Function*

Enumerates caret offsets for characters in a line.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTLineEnumerateCaretOffsets(_ line: CTLine, _ block: @escaping (Double, CFIndex, Bool, UnsafeMutablePointer<Bool>) -> Void)
```

## Parameters

- `line`: The line to enumerate.
- `block`: The block to invoke once for each logical caret edge in the line, in left-to-right visual order. The block’s `offset` parameter is relative to the line origin. The block’s `leadingEdge` parameter specifies logical order.

## See Also

### Getting Line Positioning

- [`CTLineGetStringIndexForPosition(_:_:)`](ctlinegetstringindexforposition(____)~307921.md) — Performs hit testing.
- [`CTLineGetOffsetForStringIndex(_:_:_:)`](ctlinegetoffsetforstringindex(______)~eaf36a.md) — Determines the graphical offset or offsets for a string index.
