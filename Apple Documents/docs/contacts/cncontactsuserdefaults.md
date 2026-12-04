---
title: "CNContactsUserDefaults"
path: /documentation/contacts/cncontactsuserdefaults
url: https://developer.apple.com/documentation/contacts/cncontactsuserdefaults
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNContactsUserDefaults

*Class*

An object that defines the default options to use when displaying contacts.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNContactsUserDefaults
```

## Topics

### Getting the Shared Database

- [`shared()`](cncontactsuserdefaults/shared().md) — The singleton contacts user defaults object.

### Getting the Default Values

- [`countryCode`](cncontactsuserdefaults/countrycode.md) — An ISO country code.
- [`sortOrder`](cncontactsuserdefaults/sortorder.md) — Default sorting order by name.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Formatters

- [`CNContactFormatter`](cncontactformatter.md) — An object that you use to format contact information before displaying it to the user.
- [`CNPostalAddressFormatter`](cnpostaladdressformatter.md) — An object that you use to format a contact’s postal addresses.
- [`CNContactVCardSerialization`](cncontactvcardserialization.md) — An object you use to convert to and from a vCard representation of the user’s contacts.
