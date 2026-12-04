---
title: "initWithRecordType:predicate:options:"
path: /documentation/cloudkit/ckquerysubscription/initwithrecordtype:predicate:options:
url: https://developer.apple.com/documentation/cloudkit/ckquerysubscription/initwithrecordtype:predicate:options:
kind: method
module: CloudKit
platforms: "iOS 10.0+ (deprecated 10.0), iPadOS 10.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.12), tvOS 10.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 6.0+ (deprecated 6.0)"
---

# initWithRecordType:predicate:options:

*Instance Method*

Creates a query-based subscription that queries records of a specific type.

**Availability:** iOS 10.0+ (deprecated 10.0), iPadOS 10.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.12), tvOS 10.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 6.0+ (deprecated 6.0)

```occ
- (instancetype) initWithRecordType:(CKRecordType) recordType predicate:(NSPredicate *) predicate options:(CKQuerySubscriptionOptions) querySubscriptionOptions;
```

## Parameters

- `recordType`: The record’s type. You’re responsible for defining your app’s record types. This parameter must not be `nil` or an empty string.
- `predicate`: The predicate that identifies the records for inclusion in the subscription. This parameter must not be `nil`. For information about the operators that predicates support, see the discussion in [`CKQuery`](../ckquery.md).
- `querySubscriptionOptions`: A bitmask of configuration options. See [`CKQuerySubscription.Options`](options.md) for more information.

## Discussion

The subscription that this method returns is a query-based subscription with a scope that includes all of the user’s record zones. When CloudKit modifies a record that matches the specified type and predicate, it uses `querySubscriptionOptions` to determine whether to send a push notification.

## See Also

### Creating a Subscription

- [`initWithRecordType:predicate:subscriptionID:options:`](initwithrecordtype_predicate_subscriptionid_options_~d257d0.md) — Creates a named query-based subscription that queries records of a specific type.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a query-based subscription from a serialized instance.
