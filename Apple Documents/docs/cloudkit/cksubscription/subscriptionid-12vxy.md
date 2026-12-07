---
title: "subscriptionID"
path: /documentation/cloudkit/cksubscription/subscriptionid-12vxy
url: https://developer.apple.com/documentation/cloudkit/cksubscription/subscriptionid-12vxy
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 6.0+"
---

# subscriptionID

*Instance Property*

The subscription’s unique identifier.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 6.0+

```occ
@property (copy, readonly) CKSubscriptionID subscriptionID;
```

## Discussion

This property’s value is the subscription ID that you provide to the `initWithRecordType:predicate:subscriptionID:options:` or `initWithZoneID:subscriptionID:options:` methods when you create the subscription. If you use a different method to create the subscription, CloudKit automatically assigns a UUID as the subscription ID.

## See Also

### Accessing the Subscription Metadata

- [`CKSubscriptionID`](../cksubscriptionid.md) — A type that represents a subscription’s identifier.
- [`subscriptionType`](subscriptiontype-swift.property.md) — The behavior that a subscription provides.
- [`CKSubscription.SubscriptionType`](subscriptiontype-swift.enum.md) — Constants that identify a subscription’s behavior.
