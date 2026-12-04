---
title: "subscript(_:)"
path: /documentation/foundation/attributedstring/subscript(_:)-2vqsz
url: https://developer.apple.com/documentation/foundation/attributedstring/subscript(_:)-2vqsz
kind: subscript
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# subscript(_:)

*Instance Subscript*

Returns a substring of the attributed string using a range to indicate the substring bounds.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
subscript(bounds: some RangeExpression<AttributedString.Index>) -> AttributedSubstring { get set }
```
