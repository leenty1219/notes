---
title: "init(x:yStart:yEnd:domain:function:)"
path: /documentation/charts/areaplot/init(x:ystart:yend:domain:function:)-23gxe
url: https://developer.apple.com/documentation/charts/areaplot/init(x:ystart:yend:domain:function:)-23gxe
kind: init
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(x:yStart:yEnd:domain:function:)

*Initializer*

Creates a mark that fills the area between two functions (yStart, yEnd) = f(x).

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated init<S1, S2, S3>(x: S1, yStart: S2, yEnd: S3, domain: ClosedRange<Double>? = nil, function: @escaping @Sendable (Double) -> (yStart: Double, yEnd: Double)) where S1 : StringProtocol, S2 : StringProtocol, S3 : StringProtocol
```

## Discussion

Parameters:

- x: The localized string key for the x label.
- yStart: The localized string key for the start label.
- yEnd: The localized string key for the end label.
- domain: The domain of x. If set to `nil`, the domain of the chart’s x scale will be used.
- function: The function to graph. Returns a tuple of (yStart: yStart, yEnd: yEnd).

> **Note**
>
> For x values where the function is undefined or is infinity, the function is expected to return `Double.nan` or `Double.infinity` respectively.

## See Also

### Plotting functions

- [`init(x:y:domain:function:)`](init(x_y_domain_function_)-2fab1~d076e9.md) — Creates a mark that fills the area between zero and the given function.
- [`init(x:y:domain:function:)`](init(x_y_domain_function_)-1jmpp~bb1d26.md) — Creates a mark that fills the area between zero and the given function.
- [`init(x:y:domain:function:)`](init(x_y_domain_function_)-etud~bb5d22.md) — Creates a mark that fills the area between zero and the given function.
- [`init(x:y:domain:function:)`](init(x_y_domain_function_)-39eit~a5e2bc.md) — Creates a mark that fills the area between zero and the given function.
- [`init(x:yStart:yEnd:domain:function:)`](init(x_ystart_yend_domain_function_)-etcn~e18215.md) — Creates a mark that fills the area between two functions (yStart, yEnd) = f(x).
- [`init(x:yStart:yEnd:domain:function:)`](init(x_ystart_yend_domain_function_)-9gui6~37d518.md) — Creates a mark that fills the area between two functions (yStart, yEnd) = f(x).
- [`init(x:yStart:yEnd:domain:function:)`](init(x_ystart_yend_domain_function_)-5akqm~6f00df.md) — Creates a mark that fills the area between two functions (yStart, yEnd) = f(x).
