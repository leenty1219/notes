---
title: "trailingFirstTextBaseline"
path: /documentation/swiftui/alignment/trailingfirsttextbaseline
url: https://developer.apple.com/documentation/swiftui/alignment/trailingfirsttextbaseline
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# trailingFirstTextBaseline

*Type Property*

A guide that marks the trailing edge and top-most text baseline in a view.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@export(implementation) static var trailingFirstTextBaseline: Alignment { get }
```

## Discussion

This alignment combines the [`trailing`](../horizontalalignment/trailing.md) horizontal guide and the [`firstTextBaseline`](../verticalalignment/firsttextbaseline.md) vertical guide:

![A square that’s divided into four equal quadrants. The upper-](https://developer.apple.com/images/com.apple.SwiftUI/Alignment-trailingFirstTextBaseline-1-iOS@2x.png)

## See Also

### Getting text baseline guides

- [`leadingFirstTextBaseline`](leadingfirsttextbaseline.md) — A guide that marks the leading edge and top-most text baseline in a view.
- [`centerFirstTextBaseline`](centerfirsttextbaseline.md) — A guide that marks the top-most text baseline in a view.
- [`leadingLastTextBaseline`](leadinglasttextbaseline.md) — A guide that marks the leading edge and bottom-most text baseline in a view.
- [`centerLastTextBaseline`](centerlasttextbaseline.md) — A guide that marks the bottom-most text baseline in a view.
- [`trailingLastTextBaseline`](trailinglasttextbaseline.md) — A guide that marks the trailing edge and bottom-most text baseline in a view.
