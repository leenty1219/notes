---
title: "CKFetchRecordZoneChangesOperation.ZoneOptions"
path: /documentation/cloudkit/ckfetchrecordzonechangesoperation/zoneoptions
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordzonechangesoperation/zoneoptions
kind: class
module: CloudKit
platforms: "iOS 10.0+ (deprecated 12.0), iPadOS 10.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.14), tvOS 10.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 5.0)"
---

# CKFetchRecordZoneChangesOperation.ZoneOptions

*Class*

A configuration object that describes the information to fetch from a record zone.

**Availability:** iOS 10.0+ (deprecated 12.0), iPadOS 10.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.14), tvOS 10.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 5.0)

```swift
class ZoneOptions
```

## Topics

### Zone Change Options

- [`desiredKeys`](zoneoptions/desiredkeys.md) — The fields to fetch for the requested records. *(deprecated)*
- [`previousServerChangeToken`](zoneoptions/previousserverchangetoken.md) — The token that identifies the starting point for retrieving changes. *(deprecated)*
- [`resultsLimit`](zoneoptions/resultslimit.md) — The maximum number of records to fetch from the record zone. *(deprecated)*

### Initializers

- [`init(coder:)`](zoneoptions/init(coder_)~4dd5ba.md) *(deprecated)*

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

## See Also

### Deprecated Methods

- [`init(recordZoneIDs:optionsByRecordZoneID:)`](init(recordzoneids_optionsbyrecordzoneid_)~7b9d41.md) — Creates an operation for fetching record zone changes. *(deprecated)*
