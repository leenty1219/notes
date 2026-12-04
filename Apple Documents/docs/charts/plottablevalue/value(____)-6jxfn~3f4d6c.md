---
title: "value(_:_:)"
path: /documentation/charts/plottablevalue/value(_:_:)-6jxfn
url: https://developer.apple.com/documentation/charts/plottablevalue/value(_:_:)-6jxfn
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# value(_:_:)

*Type Method*

Creates a parameter value with label and value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func value<S>(_ label: S, _ range: ChartBinRange<Value>) -> PlottableValue<Value> where Value : Comparable, S : StringProtocol
```

## Parameters

- `label`: The label.
