---
title: "power(exponent:)"
path: /documentation/charts/scaletype/power(exponent:)
url: https://developer.apple.com/documentation/charts/scaletype/power(exponent:)
kind: method
module: Swift Charts
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# power(exponent:)

*Type Method*

A number scale where each range value y can be expressed as a power function of the domain value x, with `y = a * pow(x, exponent) + b`.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
static func power(exponent: Double) -> ScaleType
```

## Parameters

- `exponent`: The exponent of the power function.
