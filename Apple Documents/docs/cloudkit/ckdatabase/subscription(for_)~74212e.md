---
title: "subscription(for:)"
path: /documentation/cloudkit/ckdatabase/subscription(for:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/subscription(for:)
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# subscription(for:)

*Instance Method*

Fetches a specific subscription and returns it to an awaiting caller.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func subscription(for subscriptionID: CKSubscription.ID) async throws -> CKSubscription
```

## Parameters

- `subscriptionID`: The identifier of the subscription to fetch.

## Return Value

The fetched subscription.

## Discussion

This method throws an error if the request fails, such as when the network is unavailable or the device doesn’t have an active iCloud account.

## See Also

### Fetching Subscriptions

- [`subscriptions(for:)`](subscriptions(for_)~ccfbea.md) — Fetches the specified subscriptions and returns them to an awaiting caller.
- [`fetch(withSubscriptionIDs:completionHandler:)`](fetch(withsubscriptionids_completionhandler_)~5dc7e7.md) — Fetches the specified subscriptions and delivers them to a completion handler.
- [`fetch(withSubscriptionID:completionHandler:)`](fetch(withsubscriptionid_completionhandler_)~615b7f.md) — Fetches a specific subscription and delivers it to a completion handler.
- [`fetchAllSubscriptions(completionHandler:)`](fetchallsubscriptions(completionhandler_)~c738fe.md) — Fetches all subscriptions from the current database.
