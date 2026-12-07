---
title: "CNContact"
path: /documentation/contacts/cncontact
url: https://developer.apple.com/documentation/contacts/cncontact
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNContact

*Class*

An immutable object that stores information about a single contact, such as the contact’s first name, phone numbers, and addresses.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNContact
```

## Overview

A `CNContact` object stores an immutable copy of a contact’s information, so you cannot change the information in this object directly. Contact objects are thread-safe, so you may access them from any thread of your app.

To modify a contact’s information, call the [`mutableCopy()`](../objectivec/nsobject-swift.class/mutablecopy().md) method to obtain a [`CNMutableContact`](cnmutablecontact.md) object with the same information. After modifying the mutable contact, save your changes back to the contacts database using the [`CNContactStore`](cncontactstore.md) object.

Every contact in the contacts database has a unique ID, which you access using the [`identifier`](cncontact/identifier.md) property. The mutable and immutable versions of the same contact have the same identifier.

## Topics

### Identifying the Contact

- [`identifier`](cncontact/identifier.md) — A value that uniquely identifies a contact on the device.
- [`contactType`](cncontact/contacttype.md) — An enum identifying the contact type.
- [`CNContactType`](cncontacttype.md) — The types a contact can be.

### Getting Name Information

- [`namePrefix`](cncontact/nameprefix.md) — The name prefix of the contact.
- [`givenName`](cncontact/givenname.md) — The given name of the contact.
- [`middleName`](cncontact/middlename.md) — The middle name of the contact.
- [`familyName`](cncontact/familyname.md) — The family name of the contact.
- [`previousFamilyName`](cncontact/previousfamilyname.md) — A string for the previous family name of the contact.
- [`nameSuffix`](cncontact/namesuffix.md) — The name suffix of the contact.
- [`nickname`](cncontact/nickname.md) — The nickname of the contact.
- [`phoneticGivenName`](cncontact/phoneticgivenname.md) — The phonetic given name of the contact.
- [`phoneticMiddleName`](cncontact/phoneticmiddlename.md) — The phonetic middle name of the contact.
- [`phoneticFamilyName`](cncontact/phoneticfamilyname.md) — A string for the phonetic family name of the contact.

### Getting Work Information

- [`jobTitle`](cncontact/jobtitle.md) — The contact’s job title.
- [`departmentName`](cncontact/departmentname.md) — The name of the department associated with the contact.
- [`organizationName`](cncontact/organizationname.md) — The name of the organization associated with the contact.
- [`phoneticOrganizationName`](cncontact/phoneticorganizationname.md) — The phonetic name of the organization associated with the contact.

### Getting Addresses

- [`postalAddresses`](cncontact/postaladdresses.md) — An array of labeled postal addresses for a contact.
- [`emailAddresses`](cncontact/emailaddresses.md) — An array of labeled email addresses for the contact.
- [`urlAddresses`](cncontact/urladdresses.md) — An array of labeled URL addresses for a contact.

### Getting Phone Information

- [`phoneNumbers`](cncontact/phonenumbers.md) — An array of labeled phone numbers for a contact.

### Getting Social Profiles

- [`socialProfiles`](cncontact/socialprofiles.md) — An array of labeled social profiles for a contact.

### Getting Birthday Information

- [`birthday`](cncontact/birthday.md) — A date component for the Gregorian birthday of the contact.
- [`nonGregorianBirthday`](cncontact/nongregorianbirthday.md) — A date component for the non-Gregorian birthday of the contact.
- [`dates`](cncontact/dates.md) — An array containing labeled Gregorian dates.

### Getting Notes

- [`note`](cncontact/note.md) — A string containing notes for the contact.

### Getting Contact Images

- [`imageData`](cncontact/imagedata.md) — The profile picture of a contact.
- [`thumbnailImageData`](cncontact/thumbnailimagedata.md) — The thumbnail version of the contact’s profile picture.
- [`imageDataAvailable`](cncontact/imagedataavailable.md) — A Boolean indicating whether a contact has a profile picture.

### Getting Related Information

- [`contactRelations`](cncontact/contactrelations.md) — An array of labeled relations for the contact.
- [`instantMessageAddresses`](cncontact/instantmessageaddresses.md) — An array of labeled IM addresses for the contact.

### Localizing Contact Data

- [`localizedString(forKey:)`](cncontact/localizedstring(forkey_)~fc059f.md) — Returns a string containing the localized contact property name.

### Comparing Contacts

- [`descriptorForAllComparatorKeys()`](cncontact/descriptorforallcomparatorkeys().md) — Fetches all the keys required for the contact sort comparator.
- [`comparator(forNameSortOrder:)`](cncontact/comparator(fornamesortorder_)~aa9240.md) — Returns a comparator to sort contacts with the specified order.
- [`isUnifiedWithContact(withIdentifier:)`](cncontact/isunifiedwithcontact(withidentifier_)~05f04d.md) — Returns a Boolean indicating whether the current contact is a unified contact and includes a contact with the specified identifier.
- [`CNContactSortOrder`](cncontactsortorder.md) — Indicates the sorting order for contacts.

### Checking the Availability of Data

- [`isKeyAvailable(_:)`](cncontact/iskeyavailable(__)~459100.md) — Determines whether the contact property value for the specified key is fetched.
- [`areKeysAvailable(_:)`](cncontact/arekeysavailable(__)~101644.md) — Determines whether all contact property values for the specified keys are fetched.

### Getting Search Predicates

- [`predicateForContacts(matchingName:)`](cncontact/predicateforcontacts(matchingname_)~985f13.md) — Returns a predicate to find the contacts matching the specified name.
- [`predicateForContacts(withIdentifiers:)`](cncontact/predicateforcontacts(withidentifiers_)~f3ffb8.md) — Returns a predicate to find the contacts matching the specified identifiers.
- [`predicateForContactsInGroup(withIdentifier:)`](cncontact/predicateforcontactsingroup(withidentifier_)~72956a.md) — Returns a predicate to find the contacts that are members in the specified group.
- [`predicateForContactsInContainer(withIdentifier:)`](cncontact/predicateforcontactsincontainer(withidentifier_)~b88ae8.md) — Returns a predicate to find the contacts in the specified container.
- [`predicateForContacts(matching:)`](cncontact/predicateforcontacts(matching_)~4fe766.md) — Returns a predicate to find the contacts whose phone number matches the specified value.
- [`predicateForContacts(matchingEmailAddress:)`](cncontact/predicateforcontacts(matchingemailaddress_)~ec0b88.md) — Returns a predicate to find the contacts whose email address matches the specified value.

### Initializers

- [`init(coder:)`](cncontact/init(coder_)~4dd5ba.md)

### Instance Properties

- [`debugDescription`](cncontact/debugdescription.md)
- [`description`](cncontact/description.md)
- [`shortDebugDescription`](cncontact/shortdebugdescription.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CNMutableContact`](cnmutablecontact.md) — A mutable object that stores information about a single contact, such as the contact’s first name, phone numbers, and addresses.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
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

- [`CNMutableContact`](cnmutablecontact.md) — A mutable object that stores information about a single contact, such as the contact’s first name, phone numbers, and addresses.
- [Data Objects](data-objects.md) — Access contact-related data, such as the user’s postal address and phone number.
- [Contact Keys](contact-keys.md) — Specify contact-related properties during fetch operations.
