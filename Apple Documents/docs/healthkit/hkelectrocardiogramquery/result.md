---
title: "HKElectrocardiogramQuery.Result"
path: /documentation/healthkit/hkelectrocardiogramquery/result
url: https://developer.apple.com/documentation/healthkit/hkelectrocardiogramquery/result
kind: enum
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS, watchOS 7.0+"
---

# HKElectrocardiogramQuery.Result

*Enumeration*

Partial results for an electrocardiogram query.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS, watchOS 7.0+

```swift
enum Result
```

## Overview

The query returns a [`HKElectrocardiogramQuery.Result.measurement(_:)`](result/measurement(__)~5544f0.md) result for each voltage measurement, followed by a [`HKElectrocardiogramQuery.Result.done`](result/done.md) result.

## Topics

### Results

- [`HKElectrocardiogramQuery.Result.measurement(_:)`](result/measurement(__)~5544f0.md) — A single voltage measurement.
- [`HKElectrocardiogramQuery.Result.done`](result/done.md) — The query has finished returning voltage measurements.
- [`HKElectrocardiogramQuery.Result.error(_:)`](result/error(__)~17d764.md) — An error occurred while accessing the voltage measurements.

## See Also

### Accessing the Results

- [`init(electrocardiogram:dataHandler:)`](init(electrocardiogram_datahandler_)~8a3b05.md) — Creates a new electrocardiogram query object.
