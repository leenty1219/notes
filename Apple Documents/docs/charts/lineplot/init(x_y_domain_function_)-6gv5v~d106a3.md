---
title: "init(x:y:domain:function:)"
path: /documentation/charts/lineplot/init(x:y:domain:function:)-6gv5v
url: https://developer.apple.com/documentation/charts/lineplot/init(x:y:domain:function:)-6gv5v
kind: init
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(x:y:domain:function:)

*Initializer*

Creates a mark that graphs a function y = f(x).

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated init<S1, S2>(x: S1, y: S2, domain: ClosedRange<Double>? = nil, function: @escaping @Sendable (Double) -> Double) where S1 : StringProtocol, S2 : StringProtocol
```

## Discussion

Parameters:

- x: The x label.
- y: The y label.
- domain: The domain of x. If set to `nil`, the domain of the chart’s x scale will be used.
- function: The function to graph.

> **Note**
>
> For x values where the function is undefined or is infinity, the function is expected to return `Double.nan` or `Double.infinity` respectively.

## See Also

### Plotting functions

- [`init(x:y:domain:function:)`](init(x_y_domain_function_)-6m9gg~4830d8.md) — Creates a mark that graphs a function y = f(x).
- [`init(x:y:domain:function:)`](init(x_y_domain_function_)-1135f~5ff0f5.md) — Creates a mark that graphs a function y = f(x).
- [`init(x:y:domain:function:)`](init(x_y_domain_function_)-17i43~744956.md) — Creates a mark that graphs a function y = f(x).
