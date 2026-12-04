---
title: "tensionValues"
path: /documentation/quartzcore/cakeyframeanimation/tensionvalues
url: https://developer.apple.com/documentation/quartzcore/cakeyframeanimation/tensionvalues
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# tensionValues

*Instance Property*

An array of numbers that define the tightness of the curve.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var tensionValues: [NSNumber]? { get set }
```

## Discussion

This property is an array of [`NSNumber`](../../foundation/nsnumber.md) objects, used only for the cubic calculation modes. Positive values indicate a tighter curve while negative values indicate a rounder curve. The first value defines the behavior of the tangent to the first control point, the second value controls the second point’s tangents, and so on. If you do not specify a value for a given control point, the value `0` is used.

## See Also

### Cubic Mode Attributes

- [`continuityValues`](continuityvalues.md) — An array of numbers that define the sharpness of the timing curve’s corners.
- [`biasValues`](biasvalues.md) — An array of numbers that define the position of the curve relative to a control point.
