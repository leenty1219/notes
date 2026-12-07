---
title: "value(_:_:)"
path: /documentation/charts/plottablevalue/value(_:_:)-7k0m0
url: https://developer.apple.com/documentation/charts/plottablevalue/value(_:_:)-7k0m0
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# value(_:_:)

*Type Method*

Creates a parameter value with label key and value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func value(_ labelKey: LocalizedStringKey, _ range: ChartBinRange<Value>) -> PlottableValue<Value> where Value : Comparable
```

## Parameters

- `labelKey`: The localized string key for label.
- `range`: The parameter’s value.
