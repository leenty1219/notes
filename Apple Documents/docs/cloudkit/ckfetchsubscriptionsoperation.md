---
title: "CKFetchSubscriptionsOperation"
path: /documentation/cloudkit/ckfetchsubscriptionsoperation
url: https://developer.apple.com/documentation/cloudkit/ckfetchsubscriptionsoperation
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 6.0+"
---

# CKFetchSubscriptionsOperation

*Class*

An operation for fetching subscriptions.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 6.0+

```swift
class CKFetchSubscriptionsOperation
```

## Overview

A fetch subscriptions operation retrieves subscriptions (with IDs you already know) from iCloud and can fetch all subscriptions for the current user.

You might fetch subscriptions so you can examine or modify their parameters — for example, to adjust the delivery options for push notifications that the subscription generates.

If you assign a handler to the [`completionBlock`](../foundation/operation/completionblock.md) property, the operation calls it after it executes and passes it the results. Use the handler to perform any housekeeping tasks for the operation. The handler you specify should manage any failures, whether due to an error or an explicit cancellation.

## Topics

### Creating a Fetch Subscriptions Operation

- [`init(subscriptionIDs:)`](ckfetchsubscriptionsoperation/init(subscriptionids_)~f6dadd.md) — Creates an operation for fetching the specified subscriptions.
- [`init()`](ckfetchsubscriptionsoperation/init().md) — Creates an empty fetch subscriptions operation.

### Getting All Subscriptions

- [`fetchAllSubscriptionsOperation()`](ckfetchsubscriptionsoperation/fetchallsubscriptionsoperation().md) — Returns an operation that fetches all of the user’s subscriptions.

### Configuring the Fetch Subscriptions Operation

- [`subscriptionIDs`](ckfetchsubscriptionsoperation/subscriptionids-17f4q.md) — The IDs of the subscriptions to fetch.

### Processing the Fetch Subscription Results

- [`fetchSubscriptionCompletionBlock`](ckfetchsubscriptionsoperation/fetchsubscriptioncompletionblock-6hhpi.md) — The block to execute with the fetch results.

### Instance Properties

- [`fetchSubscriptionsResultBlock`](ckfetchsubscriptionsoperation/fetchsubscriptionsresultblock.md) — The closure to execute after CloudKit retrieves all of the subscriptions.
- [`perSubscriptionResultBlock`](ckfetchsubscriptionsoperation/persubscriptionresultblock.md) — The closure to execute when a subscription becomes available.

## Relationships

### Inherits From

- [`CKDatabaseOperation`](ckdatabaseoperation.md) — The abstract base class for operations that act upon databases in CloudKit.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Subscription Management

- [`CKModifySubscriptionsOperation`](ckmodifysubscriptionsoperation.md) — An operation for modifying one or more subscriptions.
