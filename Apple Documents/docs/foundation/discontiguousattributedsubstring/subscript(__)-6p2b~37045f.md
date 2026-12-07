---
title: "subscript(_:)"
path: /documentation/foundation/discontiguousattributedsubstring/subscript(_:)-6p2b
url: https://developer.apple.com/documentation/foundation/discontiguousattributedsubstring/subscript(_:)-6p2b
kind: subscript
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# subscript(_:)

*Instance Subscript*

Returns a discontiguous substring of this discontiguous attributed string using a set of ranges to indicate the discontiguous substring bounds.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
subscript(bounds: RangeSet<AttributedString.Index>) -> DiscontiguousAttributedSubstring { get }
```

## Parameters

- `bounds`: A set of ranges that indicate the bounds of the discontiguous substring to return.
