---
title: "multiple(factor:)"
path: /documentation/foundation/attributedstring/lineheight/multiple(factor:)
url: https://developer.apple.com/documentation/foundation/attributedstring/lineheight/multiple(factor:)
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# multiple(factor:)

*Type Method*

Constant line height based on a multiple of the point size.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static func multiple(factor: CGFloat) -> AttributedString.LineHeight
```

## Discussion

Definines the line height based on the largest point size multiplied by `factor`, regardless of the effective ascent and descent of the fonts in use.
