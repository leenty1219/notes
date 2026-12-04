---
title: "subscriptionsToSave"
path: /documentation/cloudkit/ckmodifysubscriptionsoperation/subscriptionstosave
url: https://developer.apple.com/documentation/cloudkit/ckmodifysubscriptionsoperation/subscriptionstosave
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 6.0+"
---

# subscriptionsToSave

*Instance Property*

The subscriptions to save to the database.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 6.0+

```swift
var subscriptionsToSave: [CKSubscription]? { get set }
```

## Discussion

This property contains the subscriptions that you want to save. Its initial value is the array that you pass to the [`init(subscriptionsToSave:subscriptionIDsToDelete:)`](init(subscriptionstosave_subscriptionidstodelete_)~73fa8b.md) method. Modify this property as necessary before you execute the operation or submit it to a queue. After CloudKit saves the subscriptions, it begins generating push notifications according to their criteria.

## See Also

### Configuring the Modify Subscriptions Operation

- [`subscriptionIDsToDelete`](subscriptionidstodelete-3534e.md) — The IDs of the subscriptions that you want to delete.
