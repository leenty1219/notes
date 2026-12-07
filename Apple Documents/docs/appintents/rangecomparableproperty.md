---
title: "RangeComparableProperty"
path: /documentation/appintents/rangecomparableproperty
url: https://developer.apple.com/documentation/appintents/rangecomparableproperty
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# RangeComparableProperty

*Protocol*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol RangeComparableProperty : _IntentValue, Comparable
```

## Relationships

### Inherits From

- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.

## See Also

### Range validation

- [`RangeCheckingResolver`](rangecheckingresolver.md) — An interface for validating that a value is within a parameter’s defined inclusive range.
