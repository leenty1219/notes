---
title: "kCTFramePathFillRuleAttributeName"
path: /documentation/coretext/kctframepathfillruleattributename
url: https://developer.apple.com/documentation/coretext/kctframepathfillruleattributename
kind: var
module: Core Text
platforms: "iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTFramePathFillRuleAttributeName

*Global Variable*

The key used to specify the fill rule for a frame.

**Availability:** iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTFramePathFillRuleAttributeName: CFString
```

## Discussion

The value must be a [`CFNumber`](../corefoundation/cfnumber.md) object containing a [`CTFramePathFillRule`](ctframepathfillrule.md) constant. The default value is [`CTFramePathFillRule.evenOdd`](ctframepathfillrule/evenodd.md).

## See Also

### Constants

- [`CTFrameProgression`](ctframeprogression.md) — Constants that specify frame progression types.
- [`kCTFrameProgressionAttributeName`](kctframeprogressionattributename.md) — Specifies progression for a frame.
- [`kCTFramePathWidthAttributeName`](kctframepathwidthattributename.md) — The key used to specify the frame width.
- [`kCTFrameClippingPathsAttributeName`](kctframeclippingpathsattributename.md) — Specifies array of paths to clip frame.
- [`kCTFramePathClippingPathAttributeName`](kctframepathclippingpathattributename.md) — Specifies clipping path.
