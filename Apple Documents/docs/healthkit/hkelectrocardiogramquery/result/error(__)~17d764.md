---
title: "HKElectrocardiogramQuery.Result.error(_:)"
path: /documentation/healthkit/hkelectrocardiogramquery/result/error(_:)
url: https://developer.apple.com/documentation/healthkit/hkelectrocardiogramquery/result/error(_:)
kind: case
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS, watchOS 7.0+"
---

# HKElectrocardiogramQuery.Result.error(_:)

*Case*

An error occurred while accessing the voltage measurements.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS, watchOS 7.0+

```swift
case error(any Error)
```

## See Also

### Results

- [`HKElectrocardiogramQuery.Result.measurement(_:)`](measurement(__)~5544f0.md) — A single voltage measurement.
- [`HKElectrocardiogramQuery.Result.done`](done.md) — The query has finished returning voltage measurements.
