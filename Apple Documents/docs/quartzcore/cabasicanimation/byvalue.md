---
title: "byValue"
path: /documentation/quartzcore/cabasicanimation/byvalue
url: https://developer.apple.com/documentation/quartzcore/cabasicanimation/byvalue
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# byValue

*Instance Property*

Defines the value the receiver uses to perform relative interpolation.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var byValue: Any? { get set }
```

## Discussion

See [Setting Interpolation Values](../cabasicanimation.md#Setting-Interpolation-Values) for details on how `byValue` interacts with the other interpolation values.

## See Also

### Interpolation values

- [`fromValue`](fromvalue.md) — Defines the value the receiver uses to start interpolation.
- [`toValue`](tovalue.md) — Defines the value the receiver uses to end interpolation.
