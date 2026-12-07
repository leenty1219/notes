---
title: "init(predicate:limit:resultsHandler:)"
path: /documentation/healthkit/hkuserannotatedmedicationquery/init(predicate:limit:resultshandler:)
url: https://developer.apple.com/documentation/healthkit/hkuserannotatedmedicationquery/init(predicate:limit:resultshandler:)
kind: init
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(predicate:limit:resultsHandler:)

*Initializer*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(predicate: NSPredicate?, limit: Int, resultsHandler: @escaping (HKUserAnnotatedMedicationQuery, HKUserAnnotatedMedication?, Bool, (any Error)?) -> Void)
```

## Parameters

- `predicate`: The predicate which user annotated medications should match.
- `limit`: The maximum number of  user annotated medications to return.  Pass HKObjectQueryNoLimit for no limit.
- `resultsHandler`: The block to invoke with results to deliver to the client. The results handler will be called with done = YES when there are no more user annotated medications to enumerate.

## Discussion

Returns a query that will retrieve HKUserAnnotatedMedications matching the given predicate and limit.
