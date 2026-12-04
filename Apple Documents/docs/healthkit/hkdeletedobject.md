---
title: "HKDeletedObject"
path: /documentation/healthkit/hkdeletedobject
url: https://developer.apple.com/documentation/healthkit/hkdeletedobject
kind: class
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKDeletedObject

*Class*

An object that represents a sample that has been deleted from the HealthKit store.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKDeletedObject
```

## Mentioned in

- [About the HealthKit framework](about-the-healthkit-framework.md)

## Overview

Use [`HKAnchoredObjectQuery`](hkanchoredobjectquery.md) queries to generate a list of recently deleted objects. Create a query using the [`init(type:predicate:anchor:limit:resultsHandler:)`](hkanchoredobjectquery/init(type_predicate_anchor_limit_resultshandler_)~d23783.md)method. When the system calls the result handler, it passes the `deletedObject` parameter an array of [`HKDeletedObject`](hkdeletedobject.md) instances matching the query.

Deleted objects are temporary; the system may remove them from the HealthKit store at any time to free up space. To guarantee that you receive notifications for all deleted objects, create an [`HKObserverQuery`](hkobserverquery.md) and register it for background delivery. The system then wakes your app and calls the observer query’s update handler whenever the matching objects change—including deletions. However, the query does not provide a list of deleted objects. To determine which objects were deleted, use the observer query’s update handler to create an anchored object query for the newly deleted objects.

## Topics

### Identifying Deleted Objects

- [`uuid`](hkdeletedobject/uuid.md) — The universally unique identifier (UUID) for the HealthKit object that was deleted from the store.
- [`metadata`](hkdeletedobject/metadata.md) — The metadata associated with the deleted object.

### Initializers

- [`init(coder:)`](hkdeletedobject/init(coder_)~4dd5ba.md)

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
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
