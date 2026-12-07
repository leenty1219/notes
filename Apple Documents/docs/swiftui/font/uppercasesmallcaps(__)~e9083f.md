---
title: "uppercaseSmallCaps(_:)"
path: /documentation/swiftui/font/uppercasesmallcaps(_:)
url: https://developer.apple.com/documentation/swiftui/font/uppercasesmallcaps(_:)
kind: method
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# uppercaseSmallCaps(_:)

*Instance Method*

Adjusts the font to enable/disable uppercase small capitals.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func uppercaseSmallCaps(_ isActive: Bool) -> Font
```

## Discussion

This feature controls turning capital characters into small capitals. It is generally used for words which would otherwise be set in all caps, such as acronyms, but which are desired in small-cap form to avoid disrupting the flow of text.
