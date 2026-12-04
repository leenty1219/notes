---
title: "init(fetchRequest:transaction:)"
path: /documentation/swiftui/fetchrequest/init(fetchrequest:transaction:)
url: https://developer.apple.com/documentation/swiftui/fetchrequest/init(fetchrequest:transaction:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(fetchRequest:transaction:)

*Initializer*

Creates a fully configured fetch request that uses the specified transaction when updating results.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@MainActor @preconcurrency init(fetchRequest: NSFetchRequest<Result>, transaction: Transaction)
```

## Parameters

- `fetchRequest`: An [`NSFetchRequest`](../../coredata/nsfetchrequest.md) instance that describes the search criteria for retrieving data from the persistent store.
- `transaction`: A transaction to use for user interface changes that result from changes to the fetched results.

## Discussion

Use this initializer if you need a fetch request with updates that affect the user interface based on a [`Transaction`](../transaction.md). Otherwise, use [`init(fetchRequest:animation:)`](init(fetchrequest_animation_)~eadb20.md).

## See Also

### Creating a fully configured fetch request

- [`init(fetchRequest:animation:)`](init(fetchrequest_animation_)~eadb20.md) — Creates a fully configured fetch request that uses the specified animation when updating results.
