---
title: "CNMutablePostalAddress"
path: /documentation/contacts/cnmutablepostaladdress
url: https://developer.apple.com/documentation/contacts/cnmutablepostaladdress
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNMutablePostalAddress

*Class*

A mutable representation of the postal address for a contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNMutablePostalAddress
```

## Overview

`CNMutablePostalAddress` is not a thread-safe class. To remove properties when saving a mutable postal address, set string properties to empty values.

## Topics

### Modifying the Parts of a Postal Address

- [`street`](cnmutablepostaladdress/street.md) — The street name of the address.
- [`city`](cnmutablepostaladdress/city.md) — The city name of the address.
- [`state`](cnmutablepostaladdress/state.md) — The state name of the address.
- [`postalCode`](cnmutablepostaladdress/postalcode.md) — The postal code of the address.
- [`country`](cnmutablepostaladdress/country.md) — The country or region name of the address.
- [`isoCountryCode`](cnmutablepostaladdress/isocountrycode.md) — The ISO country code, using the ISO 3166-1 alpha-2 standard.
- [`subAdministrativeArea`](cnmutablepostaladdress/subadministrativearea.md) — The subadministrative area (such as a county or other region) in a postal address.
- [`subLocality`](cnmutablepostaladdress/sublocality.md) — Additional information associated with the location, typically defined at the city or town level, in a postal address.

## Relationships

### Inherits From

- [`CNPostalAddress`](cnpostaladdress.md) — An immutable representation of the postal address for a contact.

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Addresses

- [`CNPostalAddress`](cnpostaladdress.md) — An immutable representation of the postal address for a contact.
- [`CNInstantMessageAddress`](cninstantmessageaddress.md) — An immutable object representing an instant message address for the contact.
