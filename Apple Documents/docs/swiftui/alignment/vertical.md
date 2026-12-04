---
title: "vertical"
path: /documentation/swiftui/alignment/vertical
url: https://developer.apple.com/documentation/swiftui/alignment/vertical
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# vertical

*Instance Property*

The alignment on the vertical axis.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var vertical: VerticalAlignment
```

## Discussion

Set this value when you initialize an alignment using the [`init(horizontal:vertical:)`](init(horizontal_vertical_)~23d36c.md) method. Use one of the built-in [`VerticalAlignment`](../verticalalignment.md) guides, like [`center`](../verticalalignment/center.md), or a custom guide that you create.

For information about creating custom guides, see [`AlignmentID`](../alignmentid.md).

## See Also

### Creating a custom alignment

- [`init(horizontal:vertical:)`](init(horizontal_vertical_)~23d36c.md) — Creates a custom alignment value with the specified horizontal and vertical alignment guides.
- [`horizontal`](horizontal.md) — The alignment on the horizontal axis.
