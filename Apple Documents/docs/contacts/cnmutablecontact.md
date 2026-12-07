---
title: "CNMutableContact"
path: /documentation/contacts/cnmutablecontact
url: https://developer.apple.com/documentation/contacts/cnmutablecontact
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNMutableContact

*Class*

A mutable object that stores information about a single contact, such as the contact’s first name, phone numbers, and addresses.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNMutableContact
```

## Overview

`CNMutableContact` objects are not a thread-safe class. To access the contact information in a thread-safe manner, use a [`CNContact`](cncontact.md) object instead.

You may modify only those properties whose values you fetched from the contacts database. When fetching a contact, you specify which properties you want to retrieve from the database. The contact store then populates the properties of a [`CNContact`](cncontact.md) object with those values. After creating a mutable copy of that object, you can modify only those properties for which a value exists. If you attempt to access a property that is not available, the `CNMutableContact` object throws a [`CNContactPropertyNotFetchedExceptionName`](cncontactpropertynotfetchedexceptionname.md) exception.

To remove the value for a property, set string and array properties to empty, and set all other properties to `nil`.

## Topics

### Setting the Identity of the Contact

- [`contactType`](cnmutablecontact/contacttype.md) — An enum identifying the contact type.

### Setting Name Information

- [`namePrefix`](cnmutablecontact/nameprefix.md) — The name prefix of the contact.
- [`givenName`](cnmutablecontact/givenname.md) — The given name of the contact.
- [`middleName`](cnmutablecontact/middlename.md) — The middle name of the contact.
- [`familyName`](cnmutablecontact/familyname.md) — The family name of the contact.
- [`previousFamilyName`](cnmutablecontact/previousfamilyname.md) — The previous family name of the contact.
- [`nameSuffix`](cnmutablecontact/namesuffix.md) — The name suffix of the contact.
- [`nickname`](cnmutablecontact/nickname.md) — The nickname of the contact.
- [`phoneticGivenName`](cnmutablecontact/phoneticgivenname.md) — The phonetic given name of the contact.
- [`phoneticMiddleName`](cnmutablecontact/phoneticmiddlename.md) — The phonetic middle name of the contact.
- [`phoneticFamilyName`](cnmutablecontact/phoneticfamilyname.md) — The phonetic family name of the contact.

### Setting Work Information

- [`jobTitle`](cnmutablecontact/jobtitle.md) — The contact’s job title.
- [`departmentName`](cnmutablecontact/departmentname.md) — The name of the department associated with the contact.
- [`organizationName`](cnmutablecontact/organizationname.md) — The name of the organization associated with the contact.
- [`phoneticOrganizationName`](cnmutablecontact/phoneticorganizationname.md) — The phonetic name of the organization associated with the contact.

### Setting Addresses

- [`postalAddresses`](cnmutablecontact/postaladdresses.md) — An array of labeled postal addresses for a contact.
- [`emailAddresses`](cnmutablecontact/emailaddresses.md) — An array of labeled email addresses for the contact.
- [`urlAddresses`](cnmutablecontact/urladdresses.md) — An array of labeled URL addresses for a contact.

### Setting Phone Information

- [`phoneNumbers`](cnmutablecontact/phonenumbers.md) — An array of labeled phone numbers for a contact.

### Setting Social Profiles

- [`socialProfiles`](cnmutablecontact/socialprofiles.md) — An array of labeled social profiles for a contact.

### Setting Birthday Information

- [`dates`](cnmutablecontact/dates.md) — An array containing labeled Gregorian dates.
- [`nonGregorianBirthday`](cnmutablecontact/nongregorianbirthday.md) — A date component for the non-Gregorian birthday of the contact.
- [`birthday`](cnmutablecontact/birthday.md) — A date component for the Gregorian birthday of the contact.

### Setting Notes

- [`note`](cnmutablecontact/note.md) — A string containing notes for the contact.

### Setting Images

- [`imageData`](cnmutablecontact/imagedata.md) — The profile picture of a contact.

### Relating Other Information to the Contact

- [`contactRelations`](cnmutablecontact/contactrelations.md) — An array of labeled contact relations for the contact.
- [`instantMessageAddresses`](cnmutablecontact/instantmessageaddresses.md) — An array of labeled IM addresses for the contact.

### Instance Properties

- [`id`](cnmutablecontact/id.md)

## Relationships

### Inherits From

- [`CNContact`](cncontact.md) — An immutable object that stores information about a single contact, such as the contact’s first name, phone numbers, and addresses.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Identifiable`](../swift/identifiable.md) — A class of types whose instances hold the value of an entity with stable identity.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSItemProviderReading`](../foundation/nsitemproviderreading.md) — The protocol for implementing a class to allow an item provider to create an instance of the class.
- [`NSItemProviderWriting`](../foundation/nsitemproviderwriting.md) — The protocol for implementing a class to allow an item provider to retrieve data from an instance of the class.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Contact data

- [`CNContact`](cncontact.md) — An immutable object that stores information about a single contact, such as the contact’s first name, phone numbers, and addresses.
- [Data Objects](data-objects.md) — Access contact-related data, such as the user’s postal address and phone number.
- [Contact Keys](contact-keys.md) — Specify contact-related properties during fetch operations.
