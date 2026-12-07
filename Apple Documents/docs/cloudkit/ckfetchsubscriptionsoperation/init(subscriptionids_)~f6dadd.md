---
title: "init(subscriptionIDs:)"
path: /documentation/cloudkit/ckfetchsubscriptionsoperation/init(subscriptionids:)
url: https://developer.apple.com/documentation/cloudkit/ckfetchsubscriptionsoperation/init(subscriptionids:)
kind: init
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 6.0+, Swift 4.2+"
---

# init(subscriptionIDs:)

*Initializer*

Creates an operation for fetching the specified subscriptions.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 6.0+, Swift 4.2+

```swift
convenience init(subscriptionIDs: [CKSubscription.ID])
```

## Parameters

- `subscriptionIDs`: An array of strings where each one is an ID of a subscription that you want to retrieve. This parameter sets the [`subscriptionIDs`](subscriptionids-714ct.md) property’s value. If you specify `nil`, you must set the `subscriptionIDs` property before you execute the operation.

## Discussion

After creating the operation, assign a closure to the [`fetchSubscriptionCompletionBlock`](fetchsubscriptioncompletionblock-207ep.md) property to process the results.

## See Also

### Creating a Fetch Subscriptions Operation

- [`init()`](init().md) — Creates an empty fetch subscriptions operation.
