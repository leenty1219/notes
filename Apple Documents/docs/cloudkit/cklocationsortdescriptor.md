---
title: "CKLocationSortDescriptor"
path: /documentation/cloudkit/cklocationsortdescriptor
url: https://developer.apple.com/documentation/cloudkit/cklocationsortdescriptor
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKLocationSortDescriptor

*Class*

An object for sorting records that contain location data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKLocationSortDescriptor
```

## Overview

You can add a location sort descriptor to your queries when searching for records. At creation time, you must provide the sort descriptor with a key that has a [`CLLocation`](../corelocation/cllocation.md) object as its value. The sort descriptor uses the value of that key to perform the sort.

CloudKit computes distance by drawing a direct line between the two locations that follows the curvature of the Earth. Distances don’t account for altitude changes between the two locations.

## Topics

### Creating a Location Sort Descriptor

- [`init(key:relativeLocation:)`](cklocationsortdescriptor/init(key_relativelocation_)~cefaf5.md) — Creates a location sort descriptor using the specified key and relative location.
- [`init(coder:)`](cklocationsortdescriptor/init(coder_)~4dd5ba.md) — Creates a location sort descriptor from a serialized instance.

### Accessing the Location Value

- [`relativeLocation`](cklocationsortdescriptor/relativelocation.md) — The reference location for sorting records.

### Initializers

- [`init(key:ascending:comparator:)`](cklocationsortdescriptor/init(key_ascending_comparator_)~73141f.md)

## Relationships

### Inherits From

- [`NSSortDescriptor`](../foundation/nssortdescriptor.md) — An immutable description of how to order a collection of objects according to a property common to all the objects.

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

### Queries

- [`CKQuery`](ckquery.md) — A query that describes the criteria to apply when searching for records in a database.
- [`CKQueryOperation`](ckqueryoperation.md) — An operation for executing queries in a database.
