---
title: "AttributedTextSelection.Indices.insertionPoint(_:)"
path: /documentation/swiftui/attributedtextselection/indices/insertionpoint(_:)
url: https://developer.apple.com/documentation/swiftui/attributedtextselection/indices/insertionpoint(_:)
kind: case
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AttributedTextSelection.Indices.insertionPoint(_:)

*Case*

The index of a single insertion point.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
case insertionPoint(AttributedString.Index)
```

## Discussion

The an insertion point at the `startIndex` of an attributed string is equivalent to a caret preceding the first character. An insertion point using `endIndex` is valid. It is equivalent to a caret located after the last character in the attributed string.
