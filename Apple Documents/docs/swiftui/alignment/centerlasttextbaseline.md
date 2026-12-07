---
title: "centerLastTextBaseline"
path: /documentation/swiftui/alignment/centerlasttextbaseline
url: https://developer.apple.com/documentation/swiftui/alignment/centerlasttextbaseline
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# centerLastTextBaseline

*Type Property*

A guide that marks the bottom-most text baseline in a view.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@export(implementation) static var centerLastTextBaseline: Alignment { get }
```

## Discussion

This alignment combines the [`center`](../horizontalalignment/center.md) horizontal guide and the [`lastTextBaseline`](../verticalalignment/lasttextbaseline.md) vertical guide:

![A square that’s divided into four equal quadrants. The upper-](https://developer.apple.com/images/com.apple.SwiftUI/Alignment-centerLastTextBaseline-1-iOS@2x.png)

## See Also

### Getting text baseline guides

- [`leadingFirstTextBaseline`](leadingfirsttextbaseline.md) — A guide that marks the leading edge and top-most text baseline in a view.
- [`centerFirstTextBaseline`](centerfirsttextbaseline.md) — A guide that marks the top-most text baseline in a view.
- [`trailingFirstTextBaseline`](trailingfirsttextbaseline.md) — A guide that marks the trailing edge and top-most text baseline in a view.
- [`leadingLastTextBaseline`](leadinglasttextbaseline.md) — A guide that marks the leading edge and bottom-most text baseline in a view.
- [`trailingLastTextBaseline`](trailinglasttextbaseline.md) — A guide that marks the trailing edge and bottom-most text baseline in a view.
