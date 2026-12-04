---
title: "fetch(withSubscriptionID:completionHandler:)"
path: /documentation/cloudkit/ckdatabase/fetch(withsubscriptionid:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/fetch(withsubscriptionid:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 6.0+, Swift 4.2+"
---

# fetch(withSubscriptionID:completionHandler:)

*Instance Method*

Fetches a specific subscription and delivers it to a completion handler.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 6.0+, Swift 4.2+

```swift
@preconcurrency func fetch(withSubscriptionID subscriptionID: CKSubscription.ID, completionHandler: @escaping @Sendable (CKSubscription?, (any Error)?) -> Void)
```

## Parameters

- `subscriptionID`: The identifier of the subscription to fetch.
- `completionHandler`: The closure to execute with the fetch results.

## Discussion

The completion handler takes the following parameters:

- The requested subscription, or `nil` if CloudKit can’t provide that subscription.
- An error if a problem occurs, or `nil` if the fetch completes successfully.

For information on a more convenient way to fetch specific subscriptions, see [`subscriptions(for:)`](subscriptions(for_)~ccfbea.md).

## See Also

### Fetching Subscriptions

- [`subscriptions(for:)`](subscriptions(for_)~ccfbea.md) — Fetches the specified subscriptions and returns them to an awaiting caller.
- [`fetch(withSubscriptionIDs:completionHandler:)`](fetch(withsubscriptionids_completionhandler_)~5dc7e7.md) — Fetches the specified subscriptions and delivers them to a completion handler.
- [`subscription(for:)`](subscription(for_)~74212e.md) — Fetches a specific subscription and returns it to an awaiting caller.
- [`fetchAllSubscriptions(completionHandler:)`](fetchallsubscriptions(completionhandler_)~c738fe.md) — Fetches all subscriptions from the current database.
