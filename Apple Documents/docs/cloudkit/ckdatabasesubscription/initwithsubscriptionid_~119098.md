---
title: "initWithSubscriptionID:"
path: /documentation/cloudkit/ckdatabasesubscription/initwithsubscriptionid:
url: https://developer.apple.com/documentation/cloudkit/ckdatabasesubscription/initwithsubscriptionid:
kind: method
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+"
---

# initWithSubscriptionID:

*Instance Method*

Creates a named subscription for all records in a database.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+

```occ
- (instancetype) initWithSubscriptionID:(CKSubscriptionID) subscriptionID;
```

## Parameters

- `subscriptionID`: The subscription’s name. It must be unique in the container, and must not be `nil` or an empty string.

## See Also

### Creating a Database Subscription

- [`init()`](init().md) — Creates an empty database subscription. *(deprecated)*
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a database subscription from a serialized instance.
- [`new`](new.md) — Creates an empty database subscription.
