---
title: "CNGroup"
path: /documentation/contacts/cngroup
url: https://developer.apple.com/documentation/contacts/cngroup
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNGroup

*Class*

An immutable object that represents a group of contacts.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNGroup
```

## Overview

Contacts may be members of one or more groups, depending upon their accounts.

`CNGroup` objects are thread-safe, and you may access their properties from any thread of your app.

## Topics

### Getting the Group Information

- [`name`](cngroup/name.md) — The name of the group.
- [`identifier`](cngroup/identifier.md) — The unique identifier for a group on the device.

### Generating Search Predicates for Groups

- [`predicateForGroups(withIdentifiers:)`](cngroup/predicateforgroups(withidentifiers_)~76b7d9.md) — Returns a predicate to find groups with the specified identifiers.
- [`predicateForGroupsInContainer(withIdentifier:)`](cngroup/predicateforgroupsincontainer(withidentifier_)~d9a177.md) — Returns a predicate to find groups in the specified container.
- [`predicateForSubgroupsInGroup(withIdentifier:)`](cngroup/predicateforsubgroupsingroup(withidentifier_)~ce07a2.md) — Returns a predicate to find subgroups in the specified parent group.

### Getting Group-Related Keys

- [`CNGroupIdentifierKey`](cngroupidentifierkey.md) — The identifier of the group.
- [`CNGroupNameKey`](cngroupnamekey.md) — The name of the group.

### Initializers

- [`init(coder:)`](cngroup/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CNMutableGroup`](cnmutablegroup.md) — A mutable object that represents a group of contacts.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Groups and Containers

- [`CNMutableGroup`](cnmutablegroup.md) — A mutable object that represents a group of contacts.
- [`CNContainer`](cncontainer.md) — An immutable object that represents a collection of contacts.
