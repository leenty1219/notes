---
title: "CKDatabaseOperation"
path: /documentation/cloudkit/ckdatabaseoperation
url: https://developer.apple.com/documentation/cloudkit/ckdatabaseoperation
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKDatabaseOperation

*Class*

The abstract base class for operations that act upon databases in CloudKit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKDatabaseOperation
```

## Overview

Database operations typically involve fetching and saving records and other database objects, as well as executing queries on the contents of the database. Use this class’s [`database`](ckdatabaseoperation/database.md) property to tell the operation which database to use when you execute it. Don’t subclass this class or create instances of it. Instead, create instances of one of its concrete subclasses.

## Topics

### Accessing the Database

- [`database`](ckdatabaseoperation/database.md) — The database that the operation uses.

## Relationships

### Inherits From

- [`CKOperation`](ckoperation.md) — The abstract base class for all operations that execute in a database.

### Inherited By

- [`CKFetchDatabaseChangesOperation`](ckfetchdatabasechangesoperation.md) — An operation that fetches database changes.
- [`CKFetchRecordChangesOperation`](ckfetchrecordchangesoperation.md) — An operation that reports on the changed and deleted records in the specified record zone. *(deprecated)*
- [`CKFetchRecordZoneChangesOperation`](ckfetchrecordzonechangesoperation.md) — An operation that fetches record zone changes.
- [`CKFetchRecordZonesOperation`](ckfetchrecordzonesoperation.md) — An operation for retrieving record zones from a database.
- [`CKFetchRecordsOperation`](ckfetchrecordsoperation.md) — An operation for retrieving records from a database.
- [`CKFetchSubscriptionsOperation`](ckfetchsubscriptionsoperation.md) — An operation for fetching subscriptions.
- [`CKFetchWebAuthTokenOperation`](ckfetchwebauthtokenoperation.md) — An operation that creates an authentication token for use with CloudKit web services.
- [`CKModifyRecordZonesOperation`](ckmodifyrecordzonesoperation.md) — An operation that modifies one or more record zones.
- [`CKModifyRecordsOperation`](ckmodifyrecordsoperation.md) — An operation that modifies one or more records.
- [`CKModifySubscriptionsOperation`](ckmodifysubscriptionsoperation.md) — An operation for modifying one or more subscriptions.
- [`CKQueryOperation`](ckqueryoperation.md) — An operation for executing queries in a database.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
