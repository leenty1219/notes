---
title: "fetchAllSubscriptions(completionHandler:)"
path: /documentation/cloudkit/ckdatabase/fetchallsubscriptions(completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/fetchallsubscriptions(completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# fetchAllSubscriptions(completionHandler:)

*Instance Method*

Fetches all subscriptions from the current database.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func fetchAllSubscriptions(completionHandler: @escaping @Sendable ([CKSubscription]?, (any Error)?) -> Void)
```

## Parameters

- `completionHandler`: The closure to execute with the fetch results.

## Discussion

The completion handler takes the following parameters:

- The database’s subscriptions, or `nil` if CloudKit can’t provide the subscriptions.
- An error if a problem occurs, or `nil` if the fetch completes successfully.

For information on a more configurable way to fetch all subscriptions from a specific database, see [`fetchAllSubscriptionsOperation()`](../ckfetchsubscriptionsoperation/fetchallsubscriptionsoperation().md).

## See Also

### Fetching Subscriptions

- [`subscriptions(for:)`](subscriptions(for_)~ccfbea.md) — Fetches the specified subscriptions and returns them to an awaiting caller.
- [`fetch(withSubscriptionIDs:completionHandler:)`](fetch(withsubscriptionids_completionhandler_)~5dc7e7.md) — Fetches the specified subscriptions and delivers them to a completion handler.
- [`subscription(for:)`](subscription(for_)~74212e.md) — Fetches a specific subscription and returns it to an awaiting caller.
- [`fetch(withSubscriptionID:completionHandler:)`](fetch(withsubscriptionid_completionhandler_)~615b7f.md) — Fetches a specific subscription and delivers it to a completion handler.
