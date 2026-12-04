---
title: "HKObserverQueryCompletionHandler"
path: /documentation/healthkit/hkobserverquerycompletionhandler
url: https://developer.apple.com/documentation/healthkit/hkobserverquerycompletionhandler
kind: typealias
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKObserverQueryCompletionHandler

*Type Alias*

The completion handler for background deliveries.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
typealias HKObserverQueryCompletionHandler = () -> Void
```

## Mentioned in

- [Executing Observer Queries](executing-observer-queries.md)

## Discussion

This completion handler defines a block that can be called when responding to background deliveries. If your app registers for background deliveries, HealthKit wakes your app when new data has been saved to the HealthKit store. You can specify a maximum frequency for background deliveries. HealthKit wakes your app only once during each time period that is defined by the frequency.

When HealthKit wakes your app, it calls the update handler on any observer queries that match the new data. This block is passed to the update handler. You must call this block as soon as you are done processing the incoming data. Calling this block tells HealthKit that you have successfully received the background data. If you do not call this block, HealthKit continues to attempt to launch your app using a back off algorithm. If your app fails to respond three times, HealthKit assumes that your app cannot receive data, and stops sending you background updates.

## See Also

### Related Documentation

- [`enableBackgroundDelivery(for:frequency:withCompletion:)`](hkhealthstore/enablebackgrounddelivery(for_frequency_withcompletion_)~f79bb2.md) — Enables the delivery of updates to an app running in the background.

### Creating Observer Queries

- [Executing Observer Queries](executing-observer-queries.md) — Create and run observer queries.
- [`init(sampleType:predicate:updateHandler:)`](hkobserverquery/init(sampletype_predicate_updatehandler_)~07e4d0.md) — Instantiates and returns a query that monitors the HealthKit store and responds to changes.
- [`init(queryDescriptors:updateHandler:)`](hkobserverquery/init(querydescriptors_updatehandler_)~91f2a8.md) — Creates a query that monitors the HealthKit store and responds to any changes matching any of the query descriptors you provided.
