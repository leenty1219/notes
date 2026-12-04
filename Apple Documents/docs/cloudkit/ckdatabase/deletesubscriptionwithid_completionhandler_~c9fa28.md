---
title: "deleteSubscriptionWithID:completionHandler:"
path: /documentation/cloudkit/ckdatabase/deletesubscriptionwithid:completionhandler:
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/deletesubscriptionwithid:completionhandler:
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# deleteSubscriptionWithID:completionHandler:

*Instance Method*

Deletes a specific subscription and delivers the deleted subscription’s identifier to a completion handler.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```occ
- (void) deleteSubscriptionWithID:(CKSubscriptionID) subscriptionID completionHandler:(void (^)(CKSubscriptionID subscriptionID, NSError *error)) completionHandler;
```

## Parameters

- `subscriptionID`: The identifier of the subscription to delete.
- `completionHandler`: The block to execute after CloudKit deletes the subscription.

## Discussion

The completion handler takes the following parameters:

- **`subscriptionID`**: The identifier of the deleted subscription, or `nil` if there’s an error.
- **`error`**: An error if a problem occurs, or `nil` if CloudKit successfully deletes the subscription.

For information on a more configurable way to delete subscriptions, see [`CKModifySubscriptionsOperation`](../ckmodifysubscriptionsoperation.md).

## See Also

### Modifying Subscriptions

- [`save(_:completionHandler:)`](save(__completionhandler_)-9pona~6c00b8.md) — Saves a specific subscription.
