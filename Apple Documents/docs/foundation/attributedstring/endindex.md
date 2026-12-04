---
title: "endIndex"
path: /documentation/foundation/attributedstring/endindex
url: https://developer.apple.com/documentation/foundation/attributedstring/endindex
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# endIndex

*Instance Property*

The string’s past-the-end position — the position one greater than the last valid subscript argument.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var endIndex: AttributedString.Index { get }
```

## Discussion

In an empty string, `endIndex` is equal to `startIndex`.
