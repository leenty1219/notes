---
title: "initWithRecordType:predicate:subscriptionID:options:"
path: /documentation/cloudkit/ckquerysubscription/initwithrecordtype:predicate:subscriptionid:options:
url: https://developer.apple.com/documentation/cloudkit/ckquerysubscription/initwithrecordtype:predicate:subscriptionid:options:
kind: method
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+"
---

# initWithRecordType:predicate:subscriptionID:options:

*Instance Method*

Creates a named query-based subscription that queries records of a specific type.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+

```occ
- (instancetype) initWithRecordType:(CKRecordType) recordType predicate:(NSPredicate *) predicate subscriptionID:(CKSubscriptionID) subscriptionID options:(CKQuerySubscriptionOptions) querySubscriptionOptions;
```

## Parameters

- `recordType`: The record’s type. You’re responsible for defining your app’s record types. This parameter must not be `nil` or an empty string.
- `predicate`: The predicate that identifies the records for inclusion in the subscription. This parameter must not be `nil`. For information about the operators that predicates support, see the discussion in [`CKQuery`](../ckquery.md).
- `subscriptionID`: The subscription’s name. You should provide a value that is unique in the target database, and you may not provide `nil` or an empty string.
- `querySubscriptionOptions`: A bitmask of configuration options. See [`CKQuerySubscription.Options`](options.md) for more information.

## Discussion

The subscription that this method returns is a query-based subscription with a scope that includes all of the user’s record zones. When CloudKit modifies a record that matches the specified type and predicate, it uses `querySubscriptionOptions` to determine whether to send a push notification.

## See Also

### Creating a Subscription

- [`initWithRecordType:predicate:options:`](initwithrecordtype_predicate_options_~b3a86f.md) — Creates a query-based subscription that queries records of a specific type. *(deprecated)*
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a query-based subscription from a serialized instance.
