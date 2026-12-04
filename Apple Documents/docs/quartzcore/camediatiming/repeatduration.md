---
title: "repeatDuration"
path: /documentation/quartzcore/camediatiming/repeatduration
url: https://developer.apple.com/documentation/quartzcore/camediatiming/repeatduration
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# repeatDuration

*Instance Property*

Determines how many seconds the animation will repeat for.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var repeatDuration: CFTimeInterval { get set }
```

## Discussion

Defaults to 0. If the `repeatDuration` is 0, it is ignored. If both [`repeatDuration`](repeatduration.md) and [`repeatCount`](repeatcount.md) are specified the behavior is undefined.

## See Also

### Repeating Animations

- [`repeatCount`](repeatcount.md) — Determines the number of times the animation will repeat.
