---
title: "CNContactProperty"
path: /documentation/contacts/cncontactproperty
url: https://developer.apple.com/documentation/contacts/cncontactproperty
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNContactProperty

*Class*

An object that represents a property of a contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNContactProperty
```

## Overview

A contact (that is, an instance of [`CNContact`](cncontact.md)) has properties, such as [`givenName`](cncontact/givenname.md), [`phoneNumbers`](cncontact/phonenumbers.md), and [`jobTitle`](cncontact/jobtitle.md). Each property is represented by an instance of [`CNContactProperty`](cncontactproperty.md), which provides a tuple that can contain three or five values, depending on whether the property is a member of an array of labeled values. For example, the [`phoneNumbers`](cncontact/phonenumbers.md) property is a member of an array of labeled values, so the `CNContactProperty` tuple contains the contact, key, value, identifier, and label. For the [`givenName`](cnmutablecontact/givenname.md) property, which is not contained in a labeled array, `CNContactProperty` returns a tuple that contains the contact, key, and value. The `CNContactProperty` class is used by [`CNContactPicker`](../contactsui/cncontactpicker.md) to return the user’s selected property.

## Topics

### Getting the Contact Object

- [`contact`](cncontactproperty/contact.md) — The associated contact.

### Getting the Property Information

- [`key`](cncontactproperty/key.md) — The key of the contact property.
- [`value`](cncontactproperty/value.md) — The value of the property.
- [`label`](cncontactproperty/label.md) — The label of the labeled value of the property array.
- [`identifier`](cncontactproperty/identifier.md) — The identifier of the labeled value in the array of labeled.

### Handling Exceptions

- [`CNContactPropertyNotFetchedExceptionName`](cncontactpropertynotfetchedexceptionname.md) — Exception thrown when an accessed property was not fetched.

### Initializers

- [`init(coder:)`](cncontactproperty/init(coder_)~4dd5ba.md)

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

### Generic Types

- [`CNLabeledValue`](cnlabeledvalue.md) — An immutable object that combines a contact property value with a label that describes that property.
