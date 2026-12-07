---
title: "translateZ"
path: /documentation/quartzcore/cavaluefunctionname/translatez
url: https://developer.apple.com/documentation/quartzcore/cavaluefunctionname/translatez
kind: property
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# translateZ

*Type Property*

A value function translates by the input value along the z-axis. Animations referencing this value function must provide a single input value.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
static let translateZ: CAValueFunctionName
```

## See Also

### Constants

- [`translate`](translate.md) — A value function that translates by the input values along all three axis. Animations using this value transform function must provide animation values in an `NSArray` of three `NSNumber` instances that specify the (x, y, z) translate va...
- [`translateX`](translatex.md) — A value function translates by the input value along the x-axis. Animations referencing this value function must provide a single input value.
- [`translateY`](translatey.md) — A value function translates by the input value along the y-axis. Animations referencing this value function must provide a single input value.
