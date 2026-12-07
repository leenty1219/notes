---
title: "correlationType"
path: /documentation/healthkit/hkcorrelation/correlationtype
url: https://developer.apple.com/documentation/healthkit/hkcorrelation/correlationtype
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# correlationType

*Instance Property*

The type for this correlation.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var correlationType: HKCorrelationType { get }
```

## Discussion

For a complete list of correlation type identifiers, see [`HKCorrelationTypeIdentifier`](../hkcorrelationtypeidentifier.md).

## See Also

### Getting Correlation Data

- [`objects`](objects.md) — The set of sample objects that make up the correlation.
- [`objects(for:)`](objects(for_)~eca8dc.md) — Returns a set containing all the objects of the specified type in the correlation.
