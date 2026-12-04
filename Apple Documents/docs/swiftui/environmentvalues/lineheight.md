---
title: "lineHeight"
path: /documentation/swiftui/environmentvalues/lineheight
url: https://developer.apple.com/documentation/swiftui/environmentvalues/lineheight
kind: property
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# lineHeight

*Instance Property*

The default line height for text influenced by this environment.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var lineHeight: AttributedString.LineHeight? { get set }
```

## Discussion

The default value is `nil`. In that case, SwiftUI automatically chooses an appropriate line height setting for each context.
