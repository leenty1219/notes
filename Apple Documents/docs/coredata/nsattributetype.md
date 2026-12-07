---
title: "NSAttributeType"
path: /documentation/coredata/nsattributetype
url: https://developer.apple.com/documentation/coredata/nsattributetype
kind: enum
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSAttributeType

*Enumeration*

The types of attribute that Core Data supports.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum NSAttributeType
```

## Mentioned in

- [Configuring Attributes](configuring-attributes.md)

## Overview

Core Data supports the following attribute types, which differentiate between bit sizes to enable data-store independence. For some types, a scalar option is available.

| **Attribute Type** | **Type** | **Scalar type** | **Scalar by default?** |
|---|---|---|---|
| Integer 16 | [`NSNumber`](../foundation/nsnumber.md) | [`int16_t`](../kernel/int16_t.md) | yes |
| Integer 32 | [`NSNumber`](../foundation/nsnumber.md) | [`int32_t`](../kernel/int32_t.md) | yes |
| Integer 64 | [`NSNumber`](../foundation/nsnumber.md) | [`int64_t`](../kernel/int64_t.md) | yes |
| Double | [`NSNumber`](../foundation/nsnumber.md) | `double` | yes |
| Float | [`NSNumber`](../foundation/nsnumber.md) | `float` | yes |
| Boolean | [`NSNumber`](../foundation/nsnumber.md) | [`BOOL`](../objectivec/bool.md) | yes |
| Date | [`NSDate`](../foundation/nsdate.md) | [`TimeInterval`](../foundation/timeinterval.md) | no |
| Decimal | [`NSDecimalNumber`](../foundation/nsdecimalnumber.md) | [`NSDecimalNumber`](../foundation/nsdecimalnumber.md) | no |
| UUID | [`NSUUID`](../foundation/nsuuid.md) | [`NSUUID`](../foundation/nsuuid.md) | no |
| URI | [`NSURL`](../foundation/nsurl.md) | — | — |
| String | [`NSString`](../foundation/nsstring.md) | — | — |
| Binary data | [`NSData`](../foundation/nsdata.md) | — | — |
| Transformable | [`NSObject`](../objectivec/nsobject-swift.class.md) | — | — |
| Composite | — | — | — |
| Undefined | — | — | — |

> **Note**
>
>  If your application uses Binary Large Objects (BLOBs) like image and sound data, prefer to store its binary data outside of the Core Data store.

## Topics

### Attribute types

- [`NSAttributeType.binaryDataAttributeType`](nsattributetype/binarydataattributetype.md) — An attribute that stores binary data.
- [`NSAttributeType.booleanAttributeType`](nsattributetype/booleanattributetype.md) — An attribute that stores a Boolean value.
- [`NSAttributeType.compositeAttributeType`](nsattributetype/compositeattributetype.md) — An attribute that derives its value by composing other attributes.
- [`NSAttributeType.dateAttributeType`](nsattributetype/dateattributetype.md) — An attribute that stores a date.
- [`NSAttributeType.decimalAttributeType`](nsattributetype/decimalattributetype.md) — An attribute that stores a decimal value.
- [`NSAttributeType.doubleAttributeType`](nsattributetype/doubleattributetype.md) — An attribute that stores a double value.
- [`NSAttributeType.floatAttributeType`](nsattributetype/floatattributetype.md) — An attribute that stores a float value.
- [`NSAttributeType.integer16AttributeType`](nsattributetype/integer16attributetype.md) — An attribute that stores a 16-bit signed integer value.
- [`NSAttributeType.integer32AttributeType`](nsattributetype/integer32attributetype.md) — An attribute that stores a 32-bit signed integer value.
- [`NSAttributeType.integer64AttributeType`](nsattributetype/integer64attributetype.md) — An attribute that stores a 64-bit signed integer value.
- [`NSAttributeType.objectIDAttributeType`](nsattributetype/objectidattributetype.md) — An attribute that stores a managed object’s ID.
- [`NSAttributeType.stringAttributeType`](nsattributetype/stringattributetype.md) — An attribute that stores a string.
- [`NSAttributeType.transformableAttributeType`](nsattributetype/transformableattributetype.md) — An attribute that uses a value transformer to derive its value.
- [`NSAttributeType.undefinedAttributeType`](nsattributetype/undefinedattributetype.md) — An attribute that doesn’t have an explicit type.
- [`NSAttributeType.URIAttributeType`](nsattributetype/uriattributetype.md) — An attribute that stores a uniform resource identifier.
- [`NSAttributeType.UUIDAttributeType`](nsattributetype/uuidattributetype.md) — An attribute that stores a universally unique identifier.

### Initializers

- [`init(rawValue:)`](nsattributetype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Standard attributes

- [`NSPropertyDescription`](nspropertydescription.md) — A description of a single property belonging to an entity.
- [`NSAttributeDescription`](nsattributedescription.md) — A description of a single attribute belonging to an entity.
- [`NSRelationshipDescription`](nsrelationshipdescription.md) — A description of a relationship between two entities.
