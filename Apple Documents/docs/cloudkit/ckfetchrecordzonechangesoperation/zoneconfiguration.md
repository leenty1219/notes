---
title: "CKFetchRecordZoneChangesOperation.ZoneConfiguration"
path: /documentation/cloudkit/ckfetchrecordzonechangesoperation/zoneconfiguration
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordzonechangesoperation/zoneconfiguration
kind: class
module: CloudKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# CKFetchRecordZoneChangesOperation.ZoneConfiguration

*Class*

A configuration object that describes the information to fetch from a record zone.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
class ZoneConfiguration
```

## Topics

### Creating a Zone Change Configuration

- [`init(previousServerChangeToken:resultsLimit:desiredKeys:)`](zoneconfiguration/init(previousserverchangetoken_resultslimit_desiredkeys_)~1e5d75.md) — Creates a zone configuration with the desired keys and a result limit for updates.

### Accessing a Zone Change Configuration

- [`previousServerChangeToken`](zoneconfiguration/previousserverchangetoken.md) — The token that identifies the starting point for retrieving changes.
- [`resultsLimit`](zoneconfiguration/resultslimit.md) — The maximum number of records to fetch from the record zone.
- [`desiredKeys`](zoneconfiguration/desiredkeys.md) — The fields to fetch for the requested records.

### Initializers

- [`init(coder:)`](zoneconfiguration/init(coder_)~4dd5ba.md)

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

### Configuring the Zone Change Operation

- [`configurationsByRecordZoneID`](configurationsbyrecordzoneid.md) — A dictionary of configurations for fetching change operations by zone identifier.
- [`fetchAllChanges`](fetchallchanges.md) — A Boolean value that indicates whether to send repeated requests to the server.
- [`recordZoneIDs`](recordzoneids.md) — The IDs of the record zones that contain the records to fetch.
