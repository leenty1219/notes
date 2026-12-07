---
title: "subscriptions(for:)"
path: /documentation/cloudkit/ckdatabase/subscriptions(for:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/subscriptions(for:)
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# subscriptions(for:)

*Instance Method*

Fetches the specified subscriptions and returns them to an awaiting caller.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func subscriptions(for ids: [CKSubscription.ID]) async throws -> [CKSubscription.ID : Result<CKSubscription, any Error>]
```

## Parameters

- `ids`: The identifiers of the subscriptions to fetch.

## Return Value

A dictionary that contains the fetched subscriptions. The dictionary uses the identifiers you specify in `ids` as its keys. The value of each key is a [`Result`](../../swift/result.md) that contains either the corresponding fetched subscription, or an error that describes why CloudKit can’t provide that subscription.

## Discussion

This method throws an error if the request fails, such as when the network is unavailable or the device doesn’t have an active iCloud account; otherwise, the returned dictionary includes any individual subscription errors.

For information on a more configurable way to fetch specific subscriptions, see [`CKFetchSubscriptionsOperation`](../ckfetchsubscriptionsoperation.md).

## See Also

### Fetching Subscriptions

- [`fetch(withSubscriptionIDs:completionHandler:)`](fetch(withsubscriptionids_completionhandler_)~5dc7e7.md) — Fetches the specified subscriptions and delivers them to a completion handler.
- [`subscription(for:)`](subscription(for_)~74212e.md) — Fetches a specific subscription and returns it to an awaiting caller.
- [`fetch(withSubscriptionID:completionHandler:)`](fetch(withsubscriptionid_completionhandler_)~615b7f.md) — Fetches a specific subscription and delivers it to a completion handler.
- [`fetchAllSubscriptions(completionHandler:)`](fetchallsubscriptions(completionhandler_)~c738fe.md) — Fetches all subscriptions from the current database.
