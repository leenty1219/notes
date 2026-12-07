---
title: "NSManagedObjectID"
path: /documentation/coredata/nsmanagedobjectid
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectid
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSManagedObjectID

*Class*

A compact, universal identifier for a managed object.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSManagedObjectID
```

## Mentioned in

- [Using Core Data in the background](using-core-data-in-the-background.md)

## Overview

This identifier forms the basis for uniquing in the Core Data Framework. A managed object ID uniquely identifies the same managed object both between managed object contexts in a single application, and in multiple applications (as in distributed systems). Identifiers contain the information needed to exactly describe an object in a persistent store (like the primary key in the database), although the detailed information is not exposed. The framework completely encapsulates the “external” information and presents a clean object oriented interface.

Object IDs can be transformed into a URI representation which can be archived and recreated later to refer back to a given object (using [`managedObjectID(forURIRepresentation:)`](nspersistentstorecoordinator/managedobjectid(forurirepresentation_)~904ff1.md) (`NSPersistentStoreCoordinator`) and [`object(with:)`](nsmanagedobjectcontext/object(with_)~771f00.md) (`NSManagedObjectContext`). For example, the last selected group in an application could be stored in the user defaults through the group object’s ID. You can also use object ID URI representations to store “weak” relationships across persistent stores (where no hard join is possible).

## Topics

### Getting Managed Object ID Information

- [`entity`](nsmanagedobjectid/entity.md) — The entity description associated with the object ID.
- [`isTemporaryID`](nsmanagedobjectid/istemporaryid.md) — A Boolean value that indicates whether the object ID is temporary.
- [`persistentStore`](nsmanagedobjectid/persistentstore.md) — The persistent store that fetched the object for the object ID.
- [`uriRepresentation()`](nsmanagedobjectid/urirepresentation().md) — Returns a URI that provides an archiveable reference to the object for the object ID.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSFetchRequestResult`](nsfetchrequestresult.md) — An abstract protocol used with parameterized fetch requests.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Object Management

- [`NSManagedObjectContext`](nsmanagedobjectcontext.md) — An object space to manipulate and track changes to managed objects.
- [`NSManagedObject`](nsmanagedobject.md) — The base class that all Core Data model objects inherit from.
