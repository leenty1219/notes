---
title: "fetch(withSubscriptionIDs:completionHandler:)"
path: /documentation/cloudkit/ckdatabase/fetch(withsubscriptionids:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/fetch(withsubscriptionids:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# fetch(withSubscriptionIDs:completionHandler:)

*Instance Method*

Fetches the specified subscriptions and delivers them to a completion handler.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
@preconcurrency func fetch(withSubscriptionIDs subscriptionIDs: [CKSubscription.ID], completionHandler: @escaping @Sendable (Result<[CKSubscription.ID : Result<CKSubscription, any Error>], any Error>) -> Void)
```

## Parameters

- `subscriptionIDs`: The identifiers of the subscriptions to fetch.
- `completionHandler`: The closure to execute with the fetch results.

## Discussion

The completion handler takes the following parameters:

- A [`Result`](../../swift/result.md) that contains either a dictionary of fetched subscriptions, or an error if the request fails, such as when the network is unavailable or the device doesn’t have an active iCloud account. When present, the dictionary uses the identifiers you specify in `subscriptionIDs` as its keys. The value of each key is a [`Result`](../../swift/result.md) that contains either the corresponding fetched subscription, or an error that describes why CloudKit can’t provide that subscription.

For information on a more configurable way to fetch specific subscriptions, see [`CKFetchSubscriptionsOperation`](../ckfetchsubscriptionsoperation.md).

## See Also

### Fetching Subscriptions

- [`subscriptions(for:)`](subscriptions(for_)~ccfbea.md) — Fetches the specified subscriptions and returns them to an awaiting caller.
- [`subscription(for:)`](subscription(for_)~74212e.md) — Fetches a specific subscription and returns it to an awaiting caller.
- [`fetch(withSubscriptionID:completionHandler:)`](fetch(withsubscriptionid_completionhandler_)~615b7f.md) — Fetches a specific subscription and delivers it to a completion handler.
- [`fetchAllSubscriptions(completionHandler:)`](fetchallsubscriptions(completionhandler_)~c738fe.md) — Fetches all subscriptions from the current database.
