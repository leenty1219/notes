---
title: "scrollIndicators"
path: /documentation/swiftui/contentmarginplacement/scrollindicators
url: https://developer.apple.com/documentation/swiftui/contentmarginplacement/scrollindicators
kind: property
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# scrollIndicators

*Type Property*

The scroll indicators placement.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static var scrollIndicators: ContentMarginPlacement { get }
```

## Discussion

Scrollable views like [`ScrollView`](../scrollview.md) will use this placement to inset their scroll indicators, but not their content.

## See Also

### Getting the placement

- [`automatic`](automatic.md) — The automatic placement.
- [`scrollContent`](scrollcontent.md) — The scroll content placement.
