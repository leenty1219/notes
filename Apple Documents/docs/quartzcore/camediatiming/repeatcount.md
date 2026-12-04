---
title: "repeatCount"
path: /documentation/quartzcore/camediatiming/repeatcount
url: https://developer.apple.com/documentation/quartzcore/camediatiming/repeatcount
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# repeatCount

*Instance Property*

Determines the number of times the animation will repeat.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var repeatCount: Float { get set }
```

## Discussion

May be fractional. If the `repeatCount` is 0, it is ignored. Defaults to 0. If both [`repeatDuration`](repeatduration.md) and [`repeatCount`](repeatcount.md) are specified the behavior is undefined.

Setting this property to [`greatestFiniteMagnitude`](../../swift/float/greatestfinitemagnitude.md) will cause the animation to repeat forever.

## See Also

### Repeating Animations

- [`repeatDuration`](repeatduration.md) — Determines how many seconds the animation will repeat for.
