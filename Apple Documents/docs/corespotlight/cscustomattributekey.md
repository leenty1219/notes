---
title: "CSCustomAttributeKey"
path: /documentation/corespotlight/cscustomattributekey
url: https://developer.apple.com/documentation/corespotlight/cscustomattributekey
kind: class
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# CSCustomAttributeKey

*Class*

A key associated with a custom attribute for a searchable item.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
class CSCustomAttributeKey
```

## Overview

The `CSCustomAttributeKey` class defines a key that you can associate with a custom attribute for a searchable item. Item attributes provide metadata about the item that can be indexed and displayed to users in search results.

Although the Core Spotlight framework provides several predefined attributes, such as title and description, you can create a `CSCustomAttributeKey` object to specify a custom attribute that makes sense in your domain.

## Topics

### Creating a custom attribute

- [`init(keyName:)`](cscustomattributekey/init(keyname_)~eb72c4.md) — Returns a new custom attribute key with the specified name.
- [`init(keyName:searchable:searchableByDefault:unique:multiValued:)`](cscustomattributekey/init(keyname_searchable_searchablebydefault_unique_multivalued_)~3b5a06.md) — Returns a new custom attribute key with the specified name and properties.
- [`init(coder:)`](cscustomattributekey/init(coder_)~4dd5ba.md)

### Getting the attribute details

- [`keyName`](cscustomattributekey/keyname.md) — The name of the custom attribute key.
- [`isMultiValued`](cscustomattributekey/ismultivalued.md) — A Boolean value that indicates if the custom attribute is likely to have multiple values, such as arrays, associated with it.
- [`isSearchable`](cscustomattributekey/issearchable.md) — A Boolean value that indicates if the custom attribute can be specified as a search term.
- [`isSearchableByDefault`](cscustomattributekey/issearchablebydefault.md) — A Boolean value that indicates if the custom attribute should be searchable by default.
- [`isUnique`](cscustomattributekey/isunique.md) — A Boolean value that indicates if duplicate custom attribute values should be treated as the same value to save storage space.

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
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Searchable items

- [`CSSearchableItem`](cssearchableitem.md) — The details of your app-specific content that someone might search for on their devices.
- [`CSSearchableItemAttributeSet`](cssearchableitemattributeset.md) — The detailed metadata for a searchable item.
- [`CSLocalizedString`](cslocalizedstring.md) — An object that displays localized text in search results related to your app.
- [`CSPerson`](csperson.md) — An object that represents a person in the context of search results.
