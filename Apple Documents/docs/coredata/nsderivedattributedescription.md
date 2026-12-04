---
title: "NSDerivedAttributeDescription"
path: /documentation/coredata/nsderivedattributedescription
url: https://developer.apple.com/documentation/coredata/nsderivedattributedescription
kind: class
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSDerivedAttributeDescription

*Class*

A description of an attribute that derives its value by performing a calculation on a related attribute.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class NSDerivedAttributeDescription
```

## Overview

Use derived attributes to optimize fetch performance; for example:

- Create a derived `searchName` attribute to reflect a `name` attribute with case and diacritics removed for more efficient comparison.
- Create a derived `relationshipCount` attribute to reflect the number of objects in a relationship and avoid having to do a join.

Derived attributes support the following expressions:

| **Expression** | **Description** | **Example** |
|---|---|---|
| to-one keypath | A single value to replicate. | `name` or `author.name` |
| to-one keypath with a function | The result of calling a function on a single value. ![](https://developer.apple.com/images/com.apple.coredata/spacer.png) Supported functions include `canonical:`, `uppercase:`, and `lowercase:`. ![](https://developer.apple.com/images/com.apple.coredata/spacer.png) The `canonical:` function returns a case- and diacritic-insensitive String value. | `canonical:(name)` |
| to-many keypath with a function | The result of calling an aggregate function on a set of values. ![](https://developer.apple.com/images/com.apple.coredata/spacer.png) Supported functions include `@count` and `@sum`. | `friends.@count` |
| time | The current time. | `now()` |

> **Important**
>
>  Data recomputes derived attributes when you save a context. A managed object’s property does not reflect unsaved changes until you save the context and refresh the object.

## Topics

### Specifying the Derivation Expression

- [`derivationExpression`](nsderivedattributedescription/derivationexpression.md) — An expression for generating derived data.

## Relationships

### Inherits From

- [`NSAttributeDescription`](nsattributedescription.md) — A description of a single attribute belonging to an entity.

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

### Computed attributes

- [`NSCompositeAttributeDescription`](nscompositeattributedescription.md) — A description of an attribute that derives its value by composing other attributes.
