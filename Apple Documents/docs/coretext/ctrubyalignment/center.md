---
title: "CTRubyAlignment.center"
path: /documentation/coretext/ctrubyalignment/center
url: https://developer.apple.com/documentation/coretext/ctrubyalignment/center
kind: case
module: Core Text
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTRubyAlignment.center

*Case*

Centers the ruby text within the width of the base text.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case center
```

## Discussion

If the ruby text is wider than the base text, Core Text centers the base text within the width of the ruby text.

## See Also

### Constants

- [`CTRubyAlignment.auto`](auto.md) — Core Text automatically determines the alignment.
- [`CTRubyAlignment.start`](start.md) — Aligns the ruby text with the starting edge of the base text.
- [`CTRubyAlignment.end`](end.md) — Aligns the ruby text with the ending edge of the base text.
- [`CTRubyAlignment.distributeLetter`](distributeletter.md) — Distributes the ruby text evenly over the width of the base text, aligning the first and last characters of the ruby text with the first and last characters of the base text.
- [`CTRubyAlignment.distributeSpace`](distributespace.md) — Distributes the ruby text evenly over the width of the base text, adding space before the first and after the last character.
- [`CTRubyAlignment.lineEdge`](lineedge.md) — Aligns the ruby text to an adjacent line edge.
- [`CTRubyAlignment.invalid`](invalid.md) — The alignment is invalid.
