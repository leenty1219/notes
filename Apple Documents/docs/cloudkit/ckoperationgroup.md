---
title: "CKOperationGroup"
path: /documentation/cloudkit/ckoperationgroup
url: https://developer.apple.com/documentation/cloudkit/ckoperationgroup
kind: class
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# CKOperationGroup

*Class*

An explicit association between two or more operations.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class CKOperationGroup
```

## Overview

In certain situations, you might want to perform several CloudKit operations together. Grouping operations in CloudKit doesn’t ensure atomicity.

For example, when building a Calendar app, you group the following actions:

- Fetch records from CloudKit, which consists of numerous queries that fetch both new records and records with changes.
- Perform incremental fetches of records in response to a push notification.
- Update several records when the user saves a calendar event.

Associate operation groups with operations by setting their [`group`](ckoperation/group.md) property. Create a new operation group for each distinct user interaction.

## Topics

### Creating an Operation Group

- [`init()`](ckoperationgroup/init().md) — Creates an operation group.
- [`init(coder:)`](ckoperationgroup/init(coder_)~4dd5ba.md) — Creates an operation group from a serialized instance.

### Configuring an Operation Group

- [`defaultConfiguration`](ckoperationgroup/defaultconfiguration.md) — The default configuration for operations in the group.
- [`expectedReceiveSize`](ckoperationgroup/expectedreceivesize.md) — The estimated size of traffic to download from CloudKit.
- [`expectedSendSize`](ckoperationgroup/expectedsendsize.md) — The estimated size of traffic to upload to CloudKit.
- [`name`](ckoperationgroup/name.md) — The operation group’s name.
- [`operationGroupID`](ckoperationgroup/operationgroupid.md) — The operation group’s unique identifier.
- [`quantity`](ckoperationgroup/quantity.md) — The number of operations in the operation group.
- [`CKOperationGroup.TransferSize`](ckoperationgroup/transfersize.md) — Constants that represent possible data transfer sizes.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Core objects

- [`CKContainer`](ckcontainer.md) — A conduit to your app’s databases.
- [`CKDatabase`](ckdatabase.md) — An object that represents a collection of record zones and subscriptions.
