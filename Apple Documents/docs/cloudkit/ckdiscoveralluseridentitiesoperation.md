---
title: "CKDiscoverAllUserIdentitiesOperation"
path: /documentation/cloudkit/ckdiscoveralluseridentitiesoperation
url: https://developer.apple.com/documentation/cloudkit/ckdiscoveralluseridentitiesoperation
kind: class
module: CloudKit
platforms: "iOS 10.0+ (deprecated 17.0), iPadOS 10.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.12+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)"
---

# CKDiscoverAllUserIdentitiesOperation

*Class*

An operation that uses the device’s contacts to search for discoverable iCloud users.

**Availability:** iOS 10.0+ (deprecated 17.0), iPadOS 10.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.12+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)

```swift
class CKDiscoverAllUserIdentitiesOperation
```

## Overview

Use this operation to discover iCloud users that match entries in the device’s Contacts database. CloudKit uses the email addresses and phone numbers in each Contact record to search for a matching iCloud account.

Although your app doesn’t need authorization to use the Contacts database to execute this operation, if it has authorization, you can use the [`contactIdentifiers`](ckuseridentity/contactidentifiers.md) property on any returned user identity to fetch the corresponding Contact record from the database.

> **Note**
>
> This operation scales linearly with the number of email addresses and phone numbers in the device’s Contacts database, and may take some time to complete.

Before CloudKit can return a user’s identity, you must ask for their permission by calling [`requestApplicationPermission(_:completionHandler:)`](ckcontainer/requestapplicationpermission(__completionhandler_)~d7b73a.md). Do this as part of any onboarding where you can highlight the benefits of being discoverable within the context of your app.

The operation executes the handlers you provide on an internal queue it manages. You must provide handlers capable of executing on a background queue. Tasks that need access to the main queue must redirect as appropriate.

The operation calls [`discoverAllUserIdentitiesCompletionBlock`](ckdiscoveralluseridentitiesoperation/discoveralluseridentitiescompletionblock.md) after it executes and returns results. Use the completion handler to perform housekeeping tasks for the operation. It should also manage any failures, whether due to an error or an explicit cancellation.

> **Note**
>
> Because this class inherits from [`Operation`](../foundation/operation.md), you can also set the [`completionBlock`](../foundation/operation/completionblock.md) property. The operation calls both completion handlers if they’re both set.

CloudKit operations have a default QoS of [`QualityOfService.default`](../foundation/qualityofservice/default.md). Operations with this service level are discretionary. The system schedules their execution at an optimal time according to battery level and network conditions, among other factors. Use the [`qualityOfService`](../foundation/operation/qualityofservice.md) property to set a more appropriate QoS for the operation.

The following example shows how to create the operation, configure its callbacks, and execute it using the default container’s queue:

```swift
func fetchUserIdentities(
    completion: @escaping (Result<[CKUserIdentity], any Error>) -> Void) {

    var identities = [CKUserIdentity]()

    // Create an operation to discover all the iCloud users
    // in the user's Contacts database that use the app, and
    // opt in to being discoverable.
    let operation = CKDiscoverAllUserIdentitiesOperation()

    // Cache the user identities as CloudKit discovers them.
    operation.userIdentityDiscoveredBlock = { userIdentity in
        identities.append(userIdentity)
    }

    // If the operation fails, return the error to the caller.
    // Otherwise, return the array of discovered user identities.
    operation.discoverAllUserIdentitiesCompletionBlock = { error in
        if let error = error {
            completion(.failure(error))
        } else {
            completion(.success(identities))
        }
    }

    // Set an appropriate QoS and add the operation to the
    // default container's queue to execute it.
    operation.qualityOfService = .userInitiated
    CKContainer.default().add(operation)
}
```

## Topics

### Creating an Operation

- [`init()`](ckdiscoveralluseridentitiesoperation/init().md) — Creates an operation for searching the device’s contacts. *(deprecated)*

### Processing the Operation Results

- [`userIdentityDiscoveredBlock`](ckdiscoveralluseridentitiesoperation/useridentitydiscoveredblock.md) — The closure to execute for each user identity. *(deprecated)*
- [`discoverAllUserIdentitiesCompletionBlock`](ckdiscoveralluseridentitiesoperation/discoveralluseridentitiescompletionblock.md) — The closure to execute when the operation finishes. *(deprecated)*

### Instance Properties

- [`discoverAllUserIdentitiesResultBlock`](ckdiscoveralluseridentitiesoperation/discoveralluseridentitiesresultblock.md) — The closure to execute when the operation finishes. *(deprecated)*

## Relationships

### Inherits From

- [`CKOperation`](ckoperation.md) — The abstract base class for all operations that execute in a database.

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

### Deprecated classes

- [`CKDiscoverUserIdentitiesOperation`](ckdiscoveruseridentitiesoperation.md) — An operation that uses the provided criteria to search for discoverable iCloud users. *(deprecated)*
- [`CKFetchRecordChangesOperation`](ckfetchrecordchangesoperation.md) — An operation that reports on the changed and deleted records in the specified record zone. *(deprecated)*
