---
title: "lineSpacing"
path: /documentation/swiftui/environmentvalues/linespacing
url: https://developer.apple.com/documentation/swiftui/environmentvalues/linespacing
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# lineSpacing

*Instance Property*

The distance in points between the bottom of one line fragment and the top of the next.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var lineSpacing: CGFloat { get set }
```

## Discussion

This value is always nonnegative.

## See Also

### Formatting multiline text

- [`lineSpacing(_:)`](../view/linespacing(__)~c6b1d5.md) — Sets the amount of space between lines of text in this view.
- [`multilineTextAlignment(_:)`](../view/multilinetextalignment(__)~e9e6dc.md) — Sets the alignment of a text view that contains multiple lines of text.
- [`multilineTextAlignment`](multilinetextalignment.md) — An environment value that indicates how a text view aligns its lines when the content wraps or contains newlines.
