---
title: "buildLimitedAvailability(_:)"
path: /documentation/charts/chartcontentbuilder/buildlimitedavailability(_:)
url: https://developer.apple.com/documentation/charts/chartcontentbuilder/buildlimitedavailability(_:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# buildLimitedAvailability(_:)

*Type Method*

Builds a partial result that propagates or erases type information outside a compiler-controlled availability check.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func buildLimitedAvailability(_ content: some ChartContent) -> AnyChartContent
```

## Discussion

This method provides support for `if` statements with `#available()` clauses in multi-statement closures, producing content for the conditionally-available branch.
