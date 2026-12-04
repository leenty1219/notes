---
title: "save(_:completionHandler:)"
path: /documentation/cloudkit/ckdatabase/save(_:completionhandler:)-9pona
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/save(_:completionhandler:)-9pona
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# save(_:completionHandler:)

*Instance Method*

Saves a specific subscription.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func save(_ subscription: CKSubscription, completionHandler: @escaping @Sendable (CKSubscription?, (any Error)?) -> Void)
```

## Parameters

- `subscription`: The subscription to save.
- `completionHandler`: The closure to execute after CloudKit saves the subscription.

## Discussion

The completion handler takes the following parameters:

- The saved subscription (as it appears on the server), or `nil` if there’s an error.
- An error if a problem occurs, or `nil` if CloudKit successfully saves the subscription.

For information on a more convenient way to save subscriptions, see [`modifySubscriptions(saving:deleting:)`](modifysubscriptions(saving_deleting_)~768c39.md).

## See Also

### Modifying Subscriptions

- [`modifySubscriptions(saving:deleting:)`](modifysubscriptions(saving_deleting_)~768c39.md) — Modifies the specified subscriptions and returns the results to an awaiting caller.
- [`modifySubscriptions(saving:deleting:completionHandler:)`](modifysubscriptions(saving_deleting_completionhandler_)~433cfc.md) — Modifies the specified subscriptions and delivers the results to a completion handler.
- [`deleteSubscription(withID:)`](deletesubscription(withid_)~1ee816.md) — Deletes a specific subscription and returns the deleted subscription’s identifier to an awaiting caller.
- [`delete(withSubscriptionID:completionHandler:)`](delete(withsubscriptionid_completionhandler_)~ca4f61.md) — Deletes a specific subscription and delivers the deleted subscription’s identifier to a completion handler.
