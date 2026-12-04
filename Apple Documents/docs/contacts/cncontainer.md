---
title: "CNContainer"
path: /documentation/contacts/cncontainer
url: https://developer.apple.com/documentation/contacts/cncontainer
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNContainer

*Class*

An immutable object that represents a collection of contacts.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNContainer
```

## Overview

A contact can be in only one container. CardDAV accounts usually have only one container whereas Exchange accounts may have multiple containers, where each container represents an Exchange folder.

`CNContainer` objects are thread-safe, and you may access their properties from any thread of your app.

## Topics

### Getting the Container Information

- [`name`](cncontainer/name.md) — The name of the container.
- [`identifier`](cncontainer/identifier.md) — The unique identifier for a contacts container on the device.
- [`type`](cncontainer/type.md) — The type of the container.
- [`CNContainerType`](cncontainertype.md) — The container may be local on the device or associated with a server account that has contacts.

### Generating Search Predicates for Containers

- [`predicateForContainerOfContact(withIdentifier:)`](cncontainer/predicateforcontainerofcontact(withidentifier_)~011805.md) — Returns a predicate to find the container of the specified contact.
- [`predicateForContainers(withIdentifiers:)`](cncontainer/predicateforcontainers(withidentifiers_)~011478.md) — Returns a predicate to find the containers with the specified identifiers.
- [`predicateForContainerOfGroup(withIdentifier:)`](cncontainer/predicateforcontainerofgroup(withidentifier_)~33d245.md) — Returns a predicate to find the container of the specified group.

### Getting Container-Related Keys

- [`CNContainerIdentifierKey`](cncontaineridentifierkey.md) — The identifier key of the container.
- [`CNContainerNameKey`](cncontainernamekey.md) — The name of the container.
- [`CNContainerTypeKey`](cncontainertypekey.md) — The type of the container.

### Initializers

- [`init(coder:)`](cncontainer/init(coder_)~4dd5ba.md)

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

### Groups and Containers

- [`CNGroup`](cngroup.md) — An immutable object that represents a group of contacts.
- [`CNMutableGroup`](cnmutablegroup.md) — A mutable object that represents a group of contacts.
