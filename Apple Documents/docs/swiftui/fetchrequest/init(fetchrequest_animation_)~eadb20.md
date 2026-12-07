---
title: "init(fetchRequest:animation:)"
path: /documentation/swiftui/fetchrequest/init(fetchrequest:animation:)
url: https://developer.apple.com/documentation/swiftui/fetchrequest/init(fetchrequest:animation:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(fetchRequest:animation:)

*Initializer*

Creates a fully configured fetch request that uses the specified animation when updating results.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@MainActor @preconcurrency init(fetchRequest: NSFetchRequest<Result>, animation: Animation? = nil)
```

## Parameters

- `fetchRequest`: An [`NSFetchRequest`](../../coredata/nsfetchrequest.md) instance that describes the search criteria for retrieving data from the persistent store.
- `animation`: The animation to use for user interface changes that result from changes to the fetched results.

## Discussion

Use this initializer when you want to configure a fetch request with more than a predicate and sort descriptors. For example, you can vend a request from a `Quake` managed object that the [Loading and displaying a large data feed](../loading-and-displaying-a-large-data-feed.md) sample code project defines to store earthquake data. Limit the number of results to `1000` by setting a [`fetchLimit`](../../coredata/nsfetchrequest/fetchlimit.md) for the request:

```swift
extension Quake {
    var request: NSFetchRequest<Quake> {
        let request = NSFetchRequest<Quake>(entityName: "Quake")
        request.sortDescriptors = [
            NSSortDescriptor(
                keyPath: \Quake.time,
                ascending: true)]
        request.fetchLimit = 1000
        return request
    }
}
```

Use the request to define a [`FetchedResults`](../fetchedresults.md) property:

```swift
@FetchRequest(fetchRequest: Quake.request)
private var quakes: FetchedResults<Quake>
```

If you only need to configure the request’s predicate and sort descriptors, use [`init(sortDescriptors:predicate:animation:)`](init(sortdescriptors_predicate_animation_)~c57be1.md) instead. If you need to specify a [`Transaction`](../transaction.md) rather than an optional [`Animation`](../animation.md), use [`init(fetchRequest:transaction:)`](init(fetchrequest_transaction_)~7ec9a0.md).

## See Also

### Creating a fully configured fetch request

- [`init(fetchRequest:transaction:)`](init(fetchrequest_transaction_)~7ec9a0.md) — Creates a fully configured fetch request that uses the specified transaction when updating results.
