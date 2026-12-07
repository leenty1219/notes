---
title: "CKOperation"
path: /documentation/cloudkit/ckoperation
url: https://developer.apple.com/documentation/cloudkit/ckoperation
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKOperation

*Class*

The abstract base class for all operations that execute in a database.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKOperation
```

## Mentioned in

- [Encrypting User Data](encrypting-user-data.md)
- [Deciding whether CloudKit is right for your app](deciding-whether-cloudkit-is-right-for-your-app.md)

## Overview

All CloudKit operations descend from `CKOperation`, which provides the infrastructure for executing tasks in one of your app’s containers. Don’t subclass or create instances of this class directly. Instead, create instances of one of its concrete subclasses.

Use the properties of this class to configure the behavior of the operation before submitting it to a queue or executing it directly. CloudKit operations involve communicating with the iCloud servers to send and receive data. You can use the properties of this class to configure the behavior of those network requests to ensure the best performance for your app.

> **Important**
>
> `CKOperation` objects have a default quality of service level of [`QualityOfService.default`](../foundation/qualityofservice/default.md) (see [`qualityOfService`](../foundation/operation/qualityofservice.md)). Operations with this service level are discretionary, and the system schedules them for an optimal time according to battery level and other factors. On iPhone, discretionary activities pause when the device is in Low Power Mode. For information about quality of service levels, see [Prioritize Work with Quality of Service Classes](https://developer.apple.com/library/archive/documentation/Performance/Conceptual/EnergyGuide-iOS/PrioritizeWorkWithQoS.html#//apple_ref/doc/uid/TP40015243-CH39) in [Energy Efficiency Guide for iOS Apps](https://developer.apple.com/library/archive/documentation/Performance/Conceptual/EnergyGuide-iOS/index.html#//apple_ref/doc/uid/TP40015243) and [Prioritize Work at the Task Level](https://developer.apple.com/library/archive/documentation/Performance/Conceptual/power_efficiency_guidelines_osx/PrioritizeWorkAtTheTaskLevel.html#//apple_ref/doc/uid/TP40013929-CH35) in [Energy Efficiency Guide for Mac Apps](https://developer.apple.com/library/archive/documentation/Performance/Conceptual/power_efficiency_guidelines_osx/index.html#//apple_ref/doc/uid/TP40013929).

### Long-Lived Operations

A *long-lived operation* is an operation that continues to run after the user closes the app. To specify a long-lived operation, set [`isLongLived`](ckoperation/islonglived.md) to [`true`](../swift/true.md), provide a completion handler, and execute the operation. To get the identifiers of all running long-lived operations, use the [`allLongLivedOperationIDs()`](ckcontainer/alllonglivedoperationids().md) method that [`CKContainer`](ckcontainer.md) provides. To get a specific long-lived operation, use the [`longLivedOperation(for:)`](ckcontainer/longlivedoperation(for_)~35cf0f.md) method. Make sure you set the completion handler of a long-lived operation before you execute it so that the system can notify you when it completes and you can process the results. Do not execute an operation, change it to long-lived, and execute it again as a long-lived operation.

**Swift**

```swift
container.fetchAllLongLivedOperationIDs(completionHandler: { (operationIDs, error) in
    if let error = error {
        print("Error fetching long lived operations: \(error)")
        // Handle error
        return
    }
    guard let identifiers = operationIDs else { return }
    for operationID in identifiers {
        container.fetchLongLivedOperation(withID: operationID, completionHandler: { (operation, error) in
            if let error = error {
                print("Error fetching operation: \(operationID)\n\(error)")
                // Handle error
                return
            }
            guard let operation = operation else { return }
            // Add callback handlers to operation
            container.add(operation)
        })
    }
})
```

**Objective-C**

```objc
[container fetchAllLongLivedOperationIDsWithCompletionHandler:^(NSArray<NSString *> *_Nullable operationIDs, NSError *_Nullable error) {
    if (error) {
        // Handle error
        return
    }
    for (NSString *operationID in operationIDs) {
        [container fetchLongLivedOperationWithID:operationID completionHandler:^(CKOperation *_Nullable operation, NSError *_Nullable error) {
            if (error) {
                // Handle error
                return
            }
            // Add callback handlers to operation
            [container addOperation:operation];
        }];
    }
}];
```

The following is the typical life cycle of a long-lived operation:

1. The app creates a long-lived operation and executes it. The daemon starts saving and sending the callbacks to the running app.
2. The app exits. The daemon continues running the long-lived operation and saves the callbacks.
3. The app launches and fetches the long-lived operation. If the operation is running or if it completed within the previous 24 hours, the daemon returns a proxy for the long-lived operation. If the operation completed more than 24 hours previously, the daemon may stop returning it in fetch requests.
4. The app runs the long-lived operation again. The daemon sends the app all the saved callbacks (it doesn’t actually rerun the operation), and continues saving the callbacks and sending them to the running app.
5. The app receives the completion callback or the app cancels the operation. The daemon stops including the operation in future fetch results.

## Topics

### Creating an Operation

- [`init()`](ckoperation/init().md) — Creates an operation.

### Identifying the Operation

- [`operationID`](ckoperation/operationid-8auuc.md) — A unique identifier for a long-lived operation.
- [`CKOperation.ID`](ckoperation/id.md) — A type that represents the ID of an operation.

### Managing the Operation’s Configuration

- [`configuration`](ckoperation/configuration-swift.property.md) — The operation’s configuration.
- [`CKOperation.Configuration`](ckoperation/configuration-swift.class.md) — An object that describes how a CloudKit operation behaves.
- [`group`](ckoperation/group.md) — The operation’s group.
- [`longLivedOperationWasPersistedBlock`](ckoperation/longlivedoperationwaspersistedblock.md) — The closure to execute when the server begins to store callbacks for the long-lived operation.

### Deprecated

- [Deprecated Symbols](ckoperation-deprecated-symbols.md) — Review unsupported symbols and their replacements.

## Relationships

### Inherits From

- [`Operation`](../foundation/operation.md) — An abstract class that represents the code and data associated with a single task.

### Inherited By

- [`CKAcceptSharesOperation`](ckacceptsharesoperation.md) — An operation that confirms a user’s participation in a share.
- [`CKDatabaseOperation`](ckdatabaseoperation.md) — The abstract base class for operations that act upon databases in CloudKit.
- [`CKDiscoverAllUserIdentitiesOperation`](ckdiscoveralluseridentitiesoperation.md) — An operation that uses the device’s contacts to search for discoverable iCloud users. *(deprecated)*
- [`CKDiscoverUserIdentitiesOperation`](ckdiscoveruseridentitiesoperation.md) — An operation that uses the provided criteria to search for discoverable iCloud users. *(deprecated)*
- [`CKFetchShareMetadataOperation`](ckfetchsharemetadataoperation.md) — An operation that fetches metadata for one or more shares.
- [`CKFetchShareParticipantsOperation`](ckfetchshareparticipantsoperation.md) — An operation that converts user identities into share participants.
- [`CKShareRequestAccessOperation`](cksharerequestaccessoperation.md)

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
