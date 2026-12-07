---
title: "perSubscriptionSaveBlock"
path: /documentation/cloudkit/ckmodifysubscriptionsoperation/persubscriptionsaveblock-8y9zn
url: https://developer.apple.com/documentation/cloudkit/ckmodifysubscriptionsoperation/persubscriptionsaveblock-8y9zn
kind: property
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# perSubscriptionSaveBlock

*Instance Property*

The closure to execute when CloudKit saves a subscription.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
var perSubscriptionSaveBlock: ((CKSubscription.ID, Result<CKSubscription, any Error>) -> Void)? { get set }
```

## Discussion

This property is a closure that returns no value and has the following parameters:

- The ID of the subscription that CloudKit saves.
- A [`Result`](../../swift/result.md) that contains either

  - The subscription that CloudKit saves
  - An error that provides information about a failure saving the subscription.

The closure executes once for each subscription in the [`subscriptionsToSave`](subscriptionstosave.md) property. Each time the closure executes, it executes serially with respect to the other subscription completion blocks of the operation.

If you intend to use this closure to process results, set it before you execute the operation or submit the operation to a queue.
