---
title: "scrollContent"
path: /documentation/swiftui/contentmarginplacement/scrollcontent
url: https://developer.apple.com/documentation/swiftui/contentmarginplacement/scrollcontent
kind: property
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# scrollContent

*Type Property*

The scroll content placement.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static var scrollContent: ContentMarginPlacement { get }
```

## Discussion

Scrollable views like [`ScrollView`](../scrollview.md) will use this placement to inset their content, but not their scroll indicators.

## See Also

### Getting the placement

- [`automatic`](automatic.md) — The automatic placement.
- [`scrollIndicators`](scrollindicators.md) — The scroll indicators placement.
