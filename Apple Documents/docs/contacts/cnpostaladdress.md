---
title: "CNPostalAddress"
path: /documentation/contacts/cnpostaladdress
url: https://developer.apple.com/documentation/contacts/cnpostaladdress
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNPostalAddress

*Class*

An immutable representation of the postal address for a contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNPostalAddress
```

## Overview

`CNPostalAddress` is a thread-safe class.

## Topics

### Getting the Parts of a Postal Address

- [`street`](cnpostaladdress/street.md) — The street name in a postal address.
- [`city`](cnpostaladdress/city.md) — The city name in a postal address.
- [`state`](cnpostaladdress/state.md) — The state name in a postal address.
- [`postalCode`](cnpostaladdress/postalcode.md) — The postal code in a postal address.
- [`country`](cnpostaladdress/country.md) — The country or region name in a postal address.
- [`isoCountryCode`](cnpostaladdress/isocountrycode.md) — The ISO country code for the country or region in a postal address, using the ISO 3166-1 alpha-2 standard.
- [`subAdministrativeArea`](cnpostaladdress/subadministrativearea.md) — The subadministrative area (such as a county or other region) in a postal address.
- [`subLocality`](cnpostaladdress/sublocality.md) — Additional information associated with the location, typically defined at the city or town level, in a postal address.

### Getting Localized Postal Values

- [`localizedString(forKey:)`](cnpostaladdress/localizedstring(forkey_)~fc059f.md) — Returns the localized name for the property associated with the specified key.
- [`CNPostalAddressStreetKey`](cnpostaladdressstreetkey.md) — The street name of the address.
- [`CNPostalAddressCityKey`](cnpostaladdresscitykey.md) — The city of the address.
- [`CNPostalAddressStateKey`](cnpostaladdressstatekey.md) — The state name of the address.
- [`CNPostalAddressPostalCodeKey`](cnpostaladdresspostalcodekey.md) — The postal code of the address.
- [`CNPostalAddressCountryKey`](cnpostaladdresscountrykey.md) — The country or region name of the address.
- [`CNPostalAddressISOCountryCodeKey`](cnpostaladdressisocountrycodekey.md) — The ISO country code of the address.

### Initializers

- [`init(coder:)`](cnpostaladdress/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CNMutablePostalAddress`](cnmutablepostaladdress.md) — A mutable representation of the postal address for a contact.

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

- [`CNMutablePostalAddress`](cnmutablepostaladdress.md) — A mutable representation of the postal address for a contact.
- [`CNInstantMessageAddress`](cninstantmessageaddress.md) — An immutable object representing an instant message address for the contact.
