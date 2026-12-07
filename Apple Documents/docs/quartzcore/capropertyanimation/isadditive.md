---
title: "isAdditive"
path: /documentation/quartzcore/capropertyanimation/isadditive
url: https://developer.apple.com/documentation/quartzcore/capropertyanimation/isadditive
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# isAdditive

*Instance Property*

Determines if the value specified by the animation is added to the current render tree value to produce the new render tree value.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var isAdditive: Bool { get set }
```

## Discussion

If [`true`](../../swift/true.md), the value specified by the animation will be added to the current render tree value of the property to produce the new render tree value. The addition function is type-dependent, e.g. for affine transforms the two matrices are concatenated. The default is [`false`](../../swift/false.md).

## See Also

### Property Value Calculation Behavior

- [`isCumulative`](iscumulative.md) — Determines if the value of the property is the value at the end of the previous repeat cycle, plus the value of the current repeat cycle.
- [`valueFunction`](valuefunction.md) — An optional value function that is applied to interpolated values.
