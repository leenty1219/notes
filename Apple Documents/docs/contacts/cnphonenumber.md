---
title: "CNPhoneNumber"
path: /documentation/contacts/cnphonenumber
url: https://developer.apple.com/documentation/contacts/cnphonenumber
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNPhoneNumber

*Class*

An immutable object representing a phone number for a contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNPhoneNumber
```

## Overview

`CNPhoneNumber` objects are thread-safe, and you may access their properties from any thread of your app.

## Topics

### Creating a Phone Number Object

- [`init(stringValue:)`](cnphonenumber/init(stringvalue_)~1ef06f.md) — Returns a new phone number object initialized with the specified phone number string.

### Getting the Phone Number

- [`stringValue`](cnphonenumber/stringvalue.md) — The string value of the phone number.

### Getting Phone-Related Keys

- [`CNContactPhoneNumbersKey`](cncontactphonenumberskey.md) — A phone numbers of a contact.

### Deprecated

- [`init()`](cnphonenumber/init().md) *(deprecated)*
- [`new()`](cnphonenumber/new().md) *(deprecated)*

### Initializers

- [`init(coder:)`](cnphonenumber/init(coder_)~4dd5ba.md)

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
