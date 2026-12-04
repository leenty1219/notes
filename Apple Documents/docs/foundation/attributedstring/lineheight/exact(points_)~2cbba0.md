---
title: "exact(points:)"
path: /documentation/foundation/attributedstring/lineheight/exact(points:)
url: https://developer.apple.com/documentation/foundation/attributedstring/lineheight/exact(points:)
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# exact(points:)

*Type Method*

Constant line height based on a fixed total.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static func exact(points: CGFloat) -> AttributedString.LineHeight
```

## Discussion

Defines the line height as the exact given total (in points), regardless of the effective ascent and descent of the fonts in use.
