---
title: "deleteSubscription(withID:)"
path: /documentation/cloudkit/ckdatabase/deletesubscription(withid:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/deletesubscription(withid:)
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# deleteSubscription(withID:)

*Instance Method*

Deletes a specific subscription and returns the deleted subscription’s identifier to an awaiting caller.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
@discardableResult func deleteSubscription(withID subscriptionID: CKSubscription.ID) async throws -> CKSubscription.ID
```

## Parameters

- `subscriptionID`: The identifier of the subscription to delete.

## Return Value

The identifier of the deleted subscription.

## Discussion

This method throws an error if the request fails, such as when the network is unavailable or the device doesn’t have an active iCloud account.

For information on a more convenient way to delete subscriptions, see [`modifySubscriptions(saving:deleting:)`](modifysubscriptions(saving_deleting_)~768c39.md).

## See Also

### Modifying Subscriptions

- [`modifySubscriptions(saving:deleting:)`](modifysubscriptions(saving_deleting_)~768c39.md) — Modifies the specified subscriptions and returns the results to an awaiting caller.
- [`modifySubscriptions(saving:deleting:completionHandler:)`](modifysubscriptions(saving_deleting_completionhandler_)~433cfc.md) — Modifies the specified subscriptions and delivers the results to a completion handler.
- [`save(_:completionHandler:)`](save(__completionhandler_)-9pona~6c00b8.md) — Saves a specific subscription.
- [`delete(withSubscriptionID:completionHandler:)`](delete(withsubscriptionid_completionhandler_)~ca4f61.md) — Deletes a specific subscription and delivers the deleted subscription’s identifier to a completion handler.
