---
title: "CNContactFormatter"
path: /documentation/contacts/cncontactformatter
url: https://developer.apple.com/documentation/contacts/cncontactformatter
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNContactFormatter

*Class*

An object that you use to format contact information before displaying it to the user.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNContactFormatter
```

## Overview

A `CNContactFormatter` object handles international ordering and delimiting for the contact name components. When formatting many contacts, create an instance of this class and use the instance methods; otherwise use the class methods.

## Topics

### Creating a formatted attributed string

- [`attributedString(from:defaultAttributes:)`](cncontactformatter/attributedstring(from_defaultattributes_)~b51e74.md) — Formats the contact name as an attributed string.
- [`attributedString(from:style:defaultAttributes:)`](cncontactformatter/attributedstring(from_style_defaultattributes_)~7ff22a.md) — Formats the contact name as an attributed string.

### Creating a formatted string

- [`string(from:)`](cncontactformatter/string(from_)~d8553b.md) — Formats the contact name.
- [`string(from:style:)`](cncontactformatter/string(from_style_)~80bc24.md) — Returns the contact name, formatted with the specified formatter.

### Specifying the formatting style

- [`style`](cncontactformatter/style.md) — The formatting style for the contact name.
- [`CNContactFormatterStyle`](cncontactformatterstyle.md) — The formatting styles for contact names.

### Getting a descriptor

- [`descriptorForRequiredKeys(for:)`](cncontactformatter/descriptorforrequiredkeys(for_)~6f7c4b.md) — Returns the required key descriptor for the specified formatting style of the contact.
- [`descriptorForRequiredKeysForDelimiter`](cncontactformatter/descriptorforrequiredkeysfordelimiter.md) — Returns the required key descriptor for the name delimiter.
- [`descriptorForRequiredKeysForNameOrder`](cncontactformatter/descriptorforrequiredkeysfornameorder.md) — Returns the required key descriptor for the display name order.

### Getting format information

- [`delimiter(for:)`](cncontactformatter/delimiter(for_)~ff70af.md) — Returns the delimiter to use between name components.
- [`nameOrder(for:)`](cncontactformatter/nameorder(for_)~571040.md) — Returns the display name order.
- [`CNContactDisplayNameOrder`](cncontactdisplaynameorder.md) — The formatting orders for contact names component.

## Relationships

### Inherits From

- [`Formatter`](../foundation/formatter.md) — An abstract class that declares an interface for objects that create, interpret, and validate the textual representation of values.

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

### Formatters

- [`CNPostalAddressFormatter`](cnpostaladdressformatter.md) — An object that you use to format a contact’s postal addresses.
- [`CNContactVCardSerialization`](cncontactvcardserialization.md) — An object you use to convert to and from a vCard representation of the user’s contacts.
- [`CNContactsUserDefaults`](cncontactsuserdefaults.md) — An object that defines the default options to use when displaying contacts.
