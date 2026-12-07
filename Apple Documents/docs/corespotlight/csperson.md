---
title: "CSPerson"
path: /documentation/corespotlight/csperson
url: https://developer.apple.com/documentation/corespotlight/csperson
kind: class
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# CSPerson

*Class*

An object that represents a person in the context of search results.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
class CSPerson
```

## Overview

A `CSPerson` object represents a person in the context of search results. You can create a `CSPerson` object when you have a display name and a contact handle of some kind, such as an email address or phone number.

If you create a `CSPerson` object to represent a specific contact, you can use the value of the contact’s identifier property for the person object’s [`contactIdentifier`](csperson/contactidentifier.md) property. Using the same value lets you avoid using names or phone numbers to look up the contact that’s associated with a person.

## Topics

### Initializing a person object

- [`init(displayName:handles:handleIdentifier:)`](csperson/init(displayname_handles_handleidentifier_)~e07944.md) — Returns a new `CSPerson` object initialized with the specified display name and contact attributes.
- [`init(coder:)`](csperson/init(coder_)~4dd5ba.md)

### Accessing person properties

- [`contactIdentifier`](csperson/contactidentifier.md) — The identifier for the contact associated with the person.
- [`displayName`](csperson/displayname.md) — A display name for the person.
- [`handleIdentifier`](csperson/handleidentifier.md) — A key that identifies the type of contact property represented by the person object’s handle.
- [`handles`](csperson/handles.md) — An array of contact handles related to the person.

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
- [`CSCustomAttributeKey`](cscustomattributekey.md) — A key associated with a custom attribute for a searchable item.
- [`CSLocalizedString`](cslocalizedstring.md) — An object that displays localized text in search results related to your app.
