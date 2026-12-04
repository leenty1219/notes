---
title: "initWithSubscriptionIDs:"
path: /documentation/cloudkit/ckfetchsubscriptionsoperation/initwithsubscriptionids:
url: https://developer.apple.com/documentation/cloudkit/ckfetchsubscriptionsoperation/initwithsubscriptionids:
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 6.0+"
---

# initWithSubscriptionIDs:

*Instance Method*

Creates an operation for fetching the specified subscriptions.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 6.0+

```occ
- (instancetype) initWithSubscriptionIDs:(NSArray<NSString *> *) subscriptionIDs;
```

## Parameters

- `subscriptionIDs`: An array of strings where each one is an ID of a subscription that you want to retrieve. This parameter sets the [`subscriptionIDs`](subscriptionids-714ct.md) property’s value. If you specify `nil`, you must set the `subscriptionIDs` property before you execute the operation.

## Discussion

After creating the operation, assign a block to the [`fetchSubscriptionCompletionBlock`](fetchsubscriptioncompletionblock-207ep.md) property to process the results.

## See Also

### Creating a Fetch Subscriptions Operation

- [`init()`](init().md) — Creates an empty fetch subscriptions operation.
