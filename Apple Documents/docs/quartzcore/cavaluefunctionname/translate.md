---
title: "translate"
path: /documentation/quartzcore/cavaluefunctionname/translate
url: https://developer.apple.com/documentation/quartzcore/cavaluefunctionname/translate
kind: property
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# translate

*Type Property*

A value function that translates by the input values along all three axis. Animations using this value transform function must provide animation values in an `NSArray` of three `NSNumber` instances that specify the (x, y, z) translate values.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
static let translate: CAValueFunctionName
```

## See Also

### Constants

- [`translateX`](translatex.md) — A value function translates by the input value along the x-axis. Animations referencing this value function must provide a single input value.
- [`translateY`](translatey.md) — A value function translates by the input value along the y-axis. Animations referencing this value function must provide a single input value.
- [`translateZ`](translatez.md) — A value function translates by the input value along the z-axis. Animations referencing this value function must provide a single input value.
