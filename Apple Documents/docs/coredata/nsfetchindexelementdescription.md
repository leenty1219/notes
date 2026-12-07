---
title: "NSFetchIndexElementDescription"
path: /documentation/coredata/nsfetchindexelementdescription
url: https://developer.apple.com/documentation/coredata/nsfetchindexelementdescription
kind: class
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSFetchIndexElementDescription

*Class*

Description of an Index Element

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class NSFetchIndexElementDescription
```

## Topics

### Creating an Index Element Description

- [`init(property:collationType:)`](nsfetchindexelementdescription/init(property_collationtype_)~bad5e9.md) — Creates an index element description using the specified property description and collation type.

### Inspecting an Index Element Description

- [`collationType`](nsfetchindexelementdescription/collationtype.md) — The type of collation that the index element uses, either binary or R-tree.
- [`indexDescription`](nsfetchindexelementdescription/indexdescription.md)
- [`isAscending`](nsfetchindexelementdescription/isascending.md) — A Boolean value that controls whether an index that supports direction is an ascending or descending index.
- [`property`](nsfetchindexelementdescription/property.md) — A property description.
- [`propertyName`](nsfetchindexelementdescription/propertyname.md) — The specified name in the property description.

### Initializers

- [`init(coder:)`](nsfetchindexelementdescription/init(coder_)~4dd5ba.md)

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
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Working with indexes

- [`NSFetchIndexElementType`](nsfetchindexelementtype.md) — Defines the possible types of index elements.
- [`NSFetchIndexDescription`](nsfetchindexdescription.md) — The description of the index.
