---
title: "CKQueryOperation.Cursor"
path: /documentation/cloudkit/ckqueryoperation/cursor-swift.class
url: https://developer.apple.com/documentation/cloudkit/ckqueryoperation/cursor-swift.class
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKQueryOperation.Cursor

*Class*

An object that marks the stopping point for a query and the starting point for retrieving the remaining results.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class Cursor
```

## Overview

You don’t create instances of this class yourself. When fetching records using a query operation, if the number of results exceeds the limit for the query, CloudKit provides a cursor. Use that cursor to create a new instance of [`CKQueryOperation`](../ckqueryoperation.md) and retrieve the next batch of results for the same query.

For information about how to use a [`CKQueryOperation.Cursor`](cursor-swift.class.md) object, see [`CKQueryOperation`](../ckqueryoperation.md).

## Topics

### Initializers

- [`init(coder:)`](cursor-swift.class/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the Query Operation

- [`query`](query.md) — The query for the search.
- [`cursor`](cursor-swift.property.md) — The cursor for continuing the search.
- [`zoneID`](zoneid.md) — The ID of the record zone that contains the records to search.
- [`resultsLimit`](resultslimit.md) — The maximum number of records to return at one time.
- [`maximumResults`](maximumresults.md) — A constant value that represents the maximum number of results CloudKit retrieves.
- [`desiredKeys`](desiredkeys-7qrse.md) — The fields of the records to fetch.
