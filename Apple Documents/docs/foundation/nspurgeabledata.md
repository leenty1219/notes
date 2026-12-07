---
title: "NSPurgeableData"
path: /documentation/foundation/nspurgeabledata
url: https://developer.apple.com/documentation/foundation/nspurgeabledata
kind: class
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSPurgeableData

*Class*

A mutable data object containing bytes that can be discarded when they’re no longer needed.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSPurgeableData
```

## Overview

[`NSPurgeableData`](nspurgeabledata.md) objects inherit their creation methods from their superclass, [`NSMutableData`](nsmutabledata.md) while providing a default implementation of the [`NSDiscardableContent`](nsdiscardablecontent.md) protocol.

All [`NSPurgeableData`](nspurgeabledata.md) objects begin “accessed” to ensure that they are not instantly discarded. The [`beginContentAccess()`](nsdiscardablecontent/begincontentaccess().md) method marks the object’s bytes as “accessed,” thus protecting them from being discarded, and must be called before accessing the object, or else an exception will be raised. This method returns [`true`](../swift/true.md) if the bytes have not been discarded and if they have been successfully marked as “accessed”. Any method that directly or indirectly accesses these bytes or their length when they are not “accessed” will raise an exception. When you are done with the data, call [`endContentAccess()`](nsdiscardablecontent/endcontentaccess().md) to allow them to be discarded in order to quickly free up memory.

You may use these objects by themselves, and do not necessarily have to use them in conjunction with [`NSCache`](nscache.md) to get the purging behavior. The [`NSCache`](nscache.md) class incorporates a caching mechanism with some auto-removal policies to ensure that its memory footprint does not get too large.

[`NSPurgeableData`](nspurgeabledata.md) objects should not be used as keys in hashing-based collections, because the value of the bytes pointer can change after every mutation of the data.

## Relationships

### Inherits From

- [`NSMutableData`](nsmutabledata.md) — An object representing a dynamic byte buffer in memory.

### Conforms To

- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`DataProtocol`](dataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous data buffers.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSDiscardableContent`](nsdiscardablecontent.md) — You implement this protocol when a class’s objects have subcomponents that can be discarded when not being used, thereby giving an application a smaller memory footprint.
- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`RandomAccessCollection`](../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Purgeable Collections

- [`NSCache`](nscache.md) — A mutable collection you use to temporarily store transient key-value pairs that are subject to eviction when resources are low.
