---
title: "CKRecordZone.Capabilities"
path: /documentation/cloudkit/ckrecordzone/capabilities-swift.struct
url: https://developer.apple.com/documentation/cloudkit/ckrecordzone/capabilities-swift.struct
kind: struct
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKRecordZone.Capabilities

*Structure*

The capabilities that a record zone supports.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
struct Capabilities
```

## Topics

### Creating Zone Capabilities

- [`init(rawValue:)`](capabilities-swift.struct/init(rawvalue_)~856649.md) — Creates a set of capabilities for a record zone.

### Zone Capabilities

- [`atomic`](capabilities-swift.struct/atomic.md) — A capability that allows atomic changes of multiple records.
- [`fetchChanges`](capabilities-swift.struct/fetchchanges.md) — A capability for fetching only the changed records from a zone.
- [`sharing`](capabilities-swift.struct/sharing.md) — A capability for sharing a specific hierarchy of records.
- [`zoneWideSharing`](capabilities-swift.struct/zonewidesharing.md) — A capability for sharing the entire contents of a record zone.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Getting the Zone Attributes

- [`zoneID`](zoneid.md) — The unique ID of the zone.
- [`capabilities`](capabilities-swift.property.md) — The capabilities that the zone supports.
