---
title: "CKModifySubscriptionsOperation"
path: /documentation/cloudkit/ckmodifysubscriptionsoperation
url: https://developer.apple.com/documentation/cloudkit/ckmodifysubscriptionsoperation
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 6.0+"
---

# CKModifySubscriptionsOperation

*Class*

An operation for modifying one or more subscriptions.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 6.0+

```swift
class CKModifySubscriptionsOperation
```

## Overview

After you create or change the configuration of a subscription, use this operation to save those changes to the server. You can also use this operation to permanently delete subscriptions.

If you assign a handler to the [`completionBlock`](../foundation/operation/completionblock.md) property, the operation calls it after it executes and passes it the results. Use the handler to perform any housekeeping tasks for the operation. The handler you specify should manage any failures, whether due to an error or an explicit cancellation.

## Topics

### Creating a Modify Subscriptions Operation

- [`init(subscriptionsToSave:subscriptionIDsToDelete:)`](ckmodifysubscriptionsoperation/init(subscriptionstosave_subscriptionidstodelete_)~73fa8b.md) — Creates an operation for saving and deleting the specified subscriptions.
- [`init()`](ckmodifysubscriptionsoperation/init().md) — Creates an empty modify subscriptions operation.

### Configuring the Modify Subscriptions Operation

- [`subscriptionsToSave`](ckmodifysubscriptionsoperation/subscriptionstosave.md) — The subscriptions to save to the database.
- [`subscriptionIDsToDelete`](ckmodifysubscriptionsoperation/subscriptionidstodelete-3534e.md) — The IDs of the subscriptions that you want to delete.

### Processing the Modify Subscription Results

- [`modifySubscriptionsCompletionBlock`](ckmodifysubscriptionsoperation/modifysubscriptionscompletionblock-7l56.md) — The closure to execute after the operation modifies the subscriptions. *(deprecated)*

### Instance Properties

- [`modifySubscriptionsResultBlock`](ckmodifysubscriptionsoperation/modifysubscriptionsresultblock.md) — The closure to execute after CloudKit modifies all of the subscriptions.
- [`perSubscriptionDeleteBlock`](ckmodifysubscriptionsoperation/persubscriptiondeleteblock-5ke2l.md) — The closure to execute when CloudKit deletes a subscription.
- [`perSubscriptionSaveBlock`](ckmodifysubscriptionsoperation/persubscriptionsaveblock-8y9zn.md) — The closure to execute when CloudKit saves a subscription.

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

- [`CKFetchSubscriptionsOperation`](ckfetchsubscriptionsoperation.md) — An operation for fetching subscriptions.
