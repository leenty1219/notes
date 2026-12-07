---
title: "init(electrocardiogram:dataHandler:)"
path: /documentation/healthkit/hkelectrocardiogramquery/init(electrocardiogram:datahandler:)
url: https://developer.apple.com/documentation/healthkit/hkelectrocardiogramquery/init(electrocardiogram:datahandler:)
kind: init
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# init(electrocardiogram:dataHandler:)

*Initializer*

Creates a new electrocardiogram query object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
init(electrocardiogram: HKElectrocardiogram, dataHandler: @escaping (HKElectrocardiogramQuery, HKElectrocardiogram.VoltageMeasurement?, Bool, (any Error)?) -> Void)
```

## Parameters

- `electrocardiogram`: The electrocardiogram sample whose voltages you want to access.
- `dataHandler`: A block that the query calls repeatedly to return the voltage data. The handler takes the following parameters:

  - **`query`**: The query that returned the results.
- **`voltageMeasurement`**: A voltage measurement.
- **`done`**: Indicates whether the query has additional voltage measurements to send.
- **`error`**: If an error occurred, this parameter contains information about the error. Otherwise it’s `nil`.

## Discussion

When you run the query, it calls the data handler once for each voltage measurement, passing the voltage data. On the last voltage measurement, it sets the `done` parameter to [`true`](../../swift/true.md). If an error occurs, it stops collecting voltage data and calls the data handler; it sets the `voltageMeasurement` parameter to `nil`, and passes in an [`NSError`](../../foundation/nserror.md) object that describes the error.

## See Also

### Accessing the Results

- [`HKElectrocardiogramQuery.Result`](result.md) — Partial results for an electrocardiogram query.
