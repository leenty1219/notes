---
title: "CKFetchWebAuthTokenOperation"
path: /documentation/cloudkit/ckfetchwebauthtokenoperation
url: https://developer.apple.com/documentation/cloudkit/ckfetchwebauthtokenoperation
kind: class
module: CloudKit
platforms: "iOS 9.2+, iPadOS 9.2+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.1+, visionOS 1.0+, watchOS 3.0+"
---

# CKFetchWebAuthTokenOperation

*Class*

An operation that creates an authentication token for use with CloudKit web services.

**Availability:** iOS 9.2+, iPadOS 9.2+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.1+, visionOS 1.0+, watchOS 3.0+

```swift
class CKFetchWebAuthTokenOperation
```

## Mentioned in

- [Changing Access Controls on User Data](changing-access-controls-on-user-data.md)

## Overview

CloudKit web services provides an HTTP interface to fetch, create, update, and delete records, zones, and subscriptions. Each request you send requires an API token, which you configure in [CloudKit Dashboard](https://icloud.developer.apple.com). You must create an API token for each container in each environment.

If you want to send a request to an endpoint that requires an authenticated user, use this operation to fetch an authentication token. Append the authentication token, along with the API token, to the endpoint’s URL. That request then acts on behalf of the current user. Authentication tokens are short-lived and expire after a single use.

For an example of using a web authentication token with a CloudKit web service, see [Changing Access Controls on User Data](changing-access-controls-on-user-data.md).

This operation executes the handlers you provide on a background queue. Tasks that need access to the main queue must redirect as appropriate.

The operation calls [`fetchWebAuthTokenCompletionBlock`](ckfetchwebauthtokenoperation/fetchwebauthtokencompletionblock.md) after it executes to provide the fetched token. Use the completion handler to perform housekeeping tasks for the operation. It should also manage any failures, whether due to an error or an explicit cancellation.

> **Note**
>
> Because this class inherits from [`Operation`](../foundation/operation.md), you can also set the [`completionBlock`](../foundation/operation/completionblock.md) property. The operation calls both completion handlers if they’re both set.

CloudKit operations have a default QoS of [`QualityOfService.default`](../foundation/qualityofservice/default.md). Operations with this service level are discretionary. The system schedules their execution at an optimal time according to battery level and network conditions, among other factors. Use the [`qualityOfService`](../foundation/operation/qualityofservice.md) property to set a more appropriate QoS for the operation.

The following example shows how to create the operation, configure its callbacks, and execute it in the user’s private database:

```swift
func fetchWebAuthToken(for apiToken: String,
    completion: @escaping (Result<String, any Error>) -> Void) {

    // Create the operation using the API token
    // that the caller provides to the method.
    let operation = CKFetchWebAuthTokenOperation(apiToken: apiToken)

    // If the operation fails, return the error to the caller.
    // Otherwise, return the fetched authentication token.
    operation.fetchWebAuthTokenCompletionBlock = { webToken, error in
        if let error = error {
            completion(.failure(error))
        } else {
            completion(.success(webToken!))
        }
    }

    // Set an appropriate QoS and add the operation to the
    // private database's queue to execute it.
    operation.qualityOfService = .utility
    CKContainer.default().privateCloudDatabase.add(operation)
}
```

## Topics

### Creating a Fetch Token Operation

- [`init(apiToken:)`](ckfetchwebauthtokenoperation/init(apitoken_)-14712~8d8dd0.md) — Creates a fetch operation for the specified API token.
- [`init()`](ckfetchwebauthtokenoperation/init().md) — Creates an empty fetch operation.

### Managing the Operation’s Configuration

- [`apiToken`](ckfetchwebauthtokenoperation/apitoken.md) — The API token that allows access to an app’s container.
- [`fetchWebAuthTokenCompletionBlock`](ckfetchwebauthtokenoperation/fetchwebauthtokencompletionblock.md) — The block to execute when the operation finishes. *(deprecated)*

### Initializers

- [`init(APIToken:)`](ckfetchwebauthtokenoperation/init(apitoken_)-6oo0y~c1ea3d.md)

### Instance Properties

- [`fetchWebAuthTokenResultBlock`](ckfetchwebauthtokenoperation/fetchwebauthtokenresultblock.md) — The closure to execute when the operation finishes.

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

### Privacy

- [Encrypting User Data](encrypting-user-data.md) — Deploy industry-standard security technologies using CloudKit encryption.
- [Providing User Access to CloudKit Data](providing-user-access-to-cloudkit-data.md) — Provide users access to the data your app stores on their behalf.
- [Changing Access Controls on User Data](changing-access-controls-on-user-data.md) — Restrict access to or remove restrictions from a user’s data at their request.
- [Responding to Requests to Delete Data](responding-to-requests-to-delete-data.md) — Provide options for users to delete their CloudKit data from your app.
- [Identifying an App’s Containers](identifying-an-app-s-containers.md) — Use Xcode’s Project navigator to find the identifiers of active CloudKit containers.
