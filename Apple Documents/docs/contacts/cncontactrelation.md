---
title: "CNContactRelation"
path: /documentation/contacts/cncontactrelation
url: https://developer.apple.com/documentation/contacts/cncontactrelation
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNContactRelation

*Class*

An immutable object that represents the relationship between one contact to another.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNContactRelation
```

## Overview

`CNContactRelation` objects are thread-safe, and you may access their properties from any thread of your app.

## Topics

### Creating a Contact Relation Object

- [`init(name:)`](cncontactrelation/init(name_)~532708.md) — Creates an object with the name of the related contact.

### Getting the Relation Name

- [`name`](cncontactrelation/name.md) — The name of the related contact.

### Getting the Common Relationship Labels

- [`CNLabelContactRelationSpouse`](cnlabelcontactrelationspouse.md) — The label for the contact’s spouse.
- [`CNLabelContactRelationPartner`](cnlabelcontactrelationpartner.md) — The label for the contact’s partner.
- [`CNLabelContactRelationDaughter`](cnlabelcontactrelationdaughter.md) — The label for the contact’s daughter.
- [`CNLabelContactRelationSon`](cnlabelcontactrelationson.md) — The label for the contact’s son.
- [`CNLabelContactRelationChild`](cnlabelcontactrelationchild.md) — The label for the contact’s child.
- [`CNLabelContactRelationFather`](cnlabelcontactrelationfather.md) — The label for the contact’s father.
- [`CNLabelContactRelationMother`](cnlabelcontactrelationmother.md) — The label for the contact’s mother.
- [`CNLabelContactRelationParent`](cnlabelcontactrelationparent.md) — The label for the contact’s parent.
- [`CNLabelContactRelationBrother`](cnlabelcontactrelationbrother.md) — The label for the contact’s brother.
- [`CNLabelContactRelationSister`](cnlabelcontactrelationsister.md) — The label for the contact’s sister.
- [`CNLabelContactRelationFriend`](cnlabelcontactrelationfriend.md) — The label for the contact’s friend.
- [`CNLabelContactRelationAssistant`](cnlabelcontactrelationassistant.md) — The label for the contact’s assistant.
- [`CNLabelContactRelationManager`](cnlabelcontactrelationmanager.md) — The label for the contact’s manager.

### Initializers

- [`init(coder:)`](cncontactrelation/init(coder_)~4dd5ba.md)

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
