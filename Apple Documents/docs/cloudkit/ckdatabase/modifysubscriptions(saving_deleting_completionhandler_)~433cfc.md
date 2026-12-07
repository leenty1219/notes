---
title: "modifySubscriptions(saving:deleting:completionHandler:)"
path: /documentation/cloudkit/ckdatabase/modifysubscriptions(saving:deleting:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/modifysubscriptions(saving:deleting:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# modifySubscriptions(saving:deleting:completionHandler:)

*Instance Method*

Modifies the specified subscriptions and delivers the results to a completion handler.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
@preconcurrency func modifySubscriptions(saving subscriptionsToSave: [CKSubscription], deleting subscriptionIDsToDelete: [CKSubscription.ID], completionHandler: @escaping @Sendable (Result<(saveResults: [CKSubscription.ID : Result<CKSubscription, any Error>], deleteResults: [CKSubscription.ID : Result<Void, any Error>]), any Error>) -> Void)
```

## Parameters

- `subscriptionsToSave`: The subscriptions to save.
- `subscriptionIDsToDelete`: The identifiers of the subscriptions to permanently delete.
- `completionHandler`: The closure to execute after CloudKit processes the changes.

## Discussion

The completion handler takes a single [`Result`](../../swift/result.md) parameter that contains either a tuple, or an error if the request fails. For example, when the network is unavailable or the device doesn’t have an active iCloud account.

When present, the tuple contains the following named elements:

- **`saveResults`**: A dictionary of saved subscriptions. The dictionary uses the identifiers of the subscriptions you specify in `subscriptionsToSave` as its keys. The value of each key is a [`Result`](../../swift/result.md) that contains either the corresponding modified subscription (as it appears on the server), or an error that describes why CloudKit can’t modify that subscription.
- **`deleteResults`**: A dictionary of deleted subscriptions. The dictionary uses the identifiers you specify in `subscriptionIDsToDelete` as its keys. The value of each key is a [`Result`](../../swift/result.md) that contains either [`Void`](../../swift/void.md) to indicate a successful deletion, or an error that describes why CloudKit can’t delete that subscription.

For information on a more configurable way to modify subscriptions, see [`CKModifySubscriptionsOperation`](../ckmodifysubscriptionsoperation.md).

## See Also

### Modifying Subscriptions

- [`modifySubscriptions(saving:deleting:)`](modifysubscriptions(saving_deleting_)~768c39.md) — Modifies the specified subscriptions and returns the results to an awaiting caller.
- [`save(_:completionHandler:)`](save(__completionhandler_)-9pona~6c00b8.md) — Saves a specific subscription.
- [`deleteSubscription(withID:)`](deletesubscription(withid_)~1ee816.md) — Deletes a specific subscription and returns the deleted subscription’s identifier to an awaiting caller.
- [`delete(withSubscriptionID:completionHandler:)`](delete(withsubscriptionid_completionhandler_)~ca4f61.md) — Deletes a specific subscription and delivers the deleted subscription’s identifier to a completion handler.
