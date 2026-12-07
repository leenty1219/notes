---
title: "inverted"
path: /documentation/regexbuilder/anchor/inverted
url: https://developer.apple.com/documentation/regexbuilder/anchor/inverted
kind: property
module: RegexBuilder
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# inverted

*Instance Property*

The inverse of this anchor, which matches at every position that this anchor does not.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
var inverted: Anchor { get }
```

## Discussion

For the [`wordBoundary`](wordboundary.md) and [`textSegmentBoundary`](textsegmentboundary.md) anchors, the inverted version corresponds to `\B` and `\Y`, respectively.
