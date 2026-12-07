---
title: "isCumulative"
path: /documentation/quartzcore/capropertyanimation/iscumulative
url: https://developer.apple.com/documentation/quartzcore/capropertyanimation/iscumulative
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# isCumulative

*Instance Property*

Determines if the value of the property is the value at the end of the previous repeat cycle, plus the value of the current repeat cycle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var isCumulative: Bool { get set }
```

## Discussion

If [`true`](../../swift/true.md), then the value of the property is the value at the end of the previous repeat cycle, plus the value of the current repeat cycle. If [`false`](../../swift/false.md), the value of the property is simply the value calculated for the current repeat cycle. The default is [`false`](../../swift/false.md).

## See Also

### Property Value Calculation Behavior

- [`isAdditive`](isadditive.md) — Determines if the value specified by the animation is added to the current render tree value to produce the new render tree value.
- [`valueFunction`](valuefunction.md) — An optional value function that is applied to interpolated values.
