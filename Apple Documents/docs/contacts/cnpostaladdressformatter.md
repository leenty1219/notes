---
title: "CNPostalAddressFormatter"
path: /documentation/contacts/cnpostaladdressformatter
url: https://developer.apple.com/documentation/contacts/cnpostaladdressformatter
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNPostalAddressFormatter

*Class*

An object that you use to format a contact’s postal addresses.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNPostalAddressFormatter
```

## Overview

A `CNPostalAddressFormatter` object handles international formatting of postal addresses. It is recommended that you create an instance of this class when formatting many postal addresses, and use the instance methods; otherwise use the class methods.

## Topics

### Generating a formatted attributed string

- [`attributedString(from:withDefaultAttributes:)`](cnpostaladdressformatter/attributedstring(from_withdefaultattributes_)~6fd9e9.md) — Returns a formatted postal address as an attributed string.
- [`attributedString(from:style:withDefaultAttributes:)`](cnpostaladdressformatter/attributedstring(from_style_withdefaultattributes_)~4f4f26.md) — Returns a postal address as an attributed string and formatted for the specified style.
- [`CNPostalAddressPropertyAttribute`](cnpostaladdresspropertyattribute.md) — An attribute that identifies the purpose of a range of characters in an attributed string.
- [`CNPostalAddressLocalizedPropertyNameAttribute`](cnpostaladdresslocalizedpropertynameattribute.md) — An attribute that identifies the localized property of postal address.

### Generating a formatted string

- [`string(from:)`](cnpostaladdressformatter/string(from_)~d8553b.md) — Returns a formatted postal address.
- [`string(from:style:)`](cnpostaladdressformatter/string(from_style_)~80bc24.md) — Returns a postal address as a string and formatted for the specified style.

### Specifying the formatting style

- [`style`](cnpostaladdressformatter/style.md) — The style to apply when formatting strings.
- [`CNPostalAddressFormatterStyle`](cnpostaladdressformatterstyle.md) — Constants for postal formatting styles.

### Getting the postal attribute keys

- [`CNPostalAddressCityKey`](cnpostaladdresscitykey.md) — The city of the address.
- [`CNPostalAddressCountryKey`](cnpostaladdresscountrykey.md) — The country or region name of the address.
- [`CNPostalAddressISOCountryCodeKey`](cnpostaladdressisocountrycodekey.md) — The ISO country code of the address.
- [`CNPostalAddressPostalCodeKey`](cnpostaladdresspostalcodekey.md) — The postal code of the address.
- [`CNPostalAddressStateKey`](cnpostaladdressstatekey.md) — The state name of the address.
- [`CNPostalAddressStreetKey`](cnpostaladdressstreetkey.md) — The street name of the address.
- [`CNPostalAddressSubAdministrativeAreaKey`](cnpostaladdresssubadministrativeareakey.md) — The subadministrative area of the address.
- [`CNPostalAddressSubLocalityKey`](cnpostaladdresssublocalitykey.md) — The sublocality of the address.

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

## See Also

### Formatters

- [`CNContactFormatter`](cncontactformatter.md) — An object that you use to format contact information before displaying it to the user.
- [`CNContactVCardSerialization`](cncontactvcardserialization.md) — An object you use to convert to and from a vCard representation of the user’s contacts.
- [`CNContactsUserDefaults`](cncontactsuserdefaults.md) — An object that defines the default options to use when displaying contacts.
