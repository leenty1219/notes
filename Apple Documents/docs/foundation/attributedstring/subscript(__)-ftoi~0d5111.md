---
title: "subscript(_:)"
path: /documentation/foundation/attributedstring/subscript(_:)-ftoi
url: https://developer.apple.com/documentation/foundation/attributedstring/subscript(_:)-ftoi
kind: subscript
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# subscript(_:)

*Instance Subscript*

Returns a discontiguous substring of this discontiguous attributed string using a set of ranges to indicate the discontiguous substring bounds.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
subscript(indices: RangeSet<AttributedString.Index>) -> DiscontiguousAttributedSubstring { get set }
```

## Parameters

- `indices`: A set of ranges that indicate the bounds of the discontiguous substring to return.
