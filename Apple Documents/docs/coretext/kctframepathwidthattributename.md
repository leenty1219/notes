---
title: "kCTFramePathWidthAttributeName"
path: /documentation/coretext/kctframepathwidthattributename
url: https://developer.apple.com/documentation/coretext/kctframepathwidthattributename
kind: var
module: Core Text
platforms: "iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTFramePathWidthAttributeName

*Global Variable*

The key used to specify the frame width.

**Availability:** iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTFramePathWidthAttributeName: CFString
```

## Discussion

The value must be a [`CFNumber`](../corefoundation/cfnumber.md) object containing a value specifying the frame width. The default width value is zero.

## See Also

### Constants

- [`CTFrameProgression`](ctframeprogression.md) — Constants that specify frame progression types.
- [`kCTFrameProgressionAttributeName`](kctframeprogressionattributename.md) — Specifies progression for a frame.
- [`kCTFramePathFillRuleAttributeName`](kctframepathfillruleattributename.md) — The key used to specify the fill rule for a frame.
- [`kCTFrameClippingPathsAttributeName`](kctframeclippingpathsattributename.md) — Specifies array of paths to clip frame.
- [`kCTFramePathClippingPathAttributeName`](kctframepathclippingpathattributename.md) — Specifies clipping path.
