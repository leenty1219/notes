---
title: "init(uniformLeadingCorners:topTrailingCorner:bottomTrailingCorner:)"
path: /documentation/swiftui/concentricrectangle/init(uniformleadingcorners:toptrailingcorner:bottomtrailingcorner:)
url: https://developer.apple.com/documentation/swiftui/concentricrectangle/init(uniformleadingcorners:toptrailingcorner:bottomtrailingcorner:)
kind: init
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(uniformLeadingCorners:topTrailingCorner:bottomTrailingCorner:)

*Initializer*

Creates a rectangle with a corner style set on the leading two corners uniformly, and two other styles for the trailing two corners respectively.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(uniformLeadingCorners: Edge.Corner.Style = .concentric, topTrailingCorner: Edge.Corner.Style = .concentric, bottomTrailingCorner: Edge.Corner.Style = .concentric)
```

## Parameters

- `uniformLeadingCorners`: The corner style to apply to the leading two corners uniformly.
- `topTrailingCorner`: The corner style for the top trailing corner.
- `bottomTrailingCorner`: The corner style for the bottom trailing corner.

## Discussion

For the two leading corners, the system calculates the radius for each corner first. Then, it selects the largest radius and applies it to each leading corner to achieve the symmetric look.

## See Also

### Creating a rectangle with uniform leading corners

- [`rect(uniformLeadingCorners:topTrailingCorner:bottomTrailingCorner:)`](../shape/rect(uniformleadingcorners_toptrailingcorner_bottomtrailingcorner_)~36438a.md) — Creates a rectangle with a corner style uniformly set on the two leading corners, and two other styles for the two trailing corners respectively.
