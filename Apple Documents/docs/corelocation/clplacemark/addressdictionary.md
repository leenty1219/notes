---
title: "addressDictionary"
path: /documentation/corelocation/clplacemark/addressdictionary
url: https://developer.apple.com/documentation/corelocation/clplacemark/addressdictionary
kind: property
module: Core Location
platforms: "iOS 5.0+ (deprecated 11.0), iPadOS 5.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.8+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0), watchOS 1.0+ (deprecated 4.0)"
---

# addressDictionary

*Instance Property*

A dictionary containing the Address Book keys and values for the placemark.

**Availability:** iOS 5.0+ (deprecated 11.0), iPadOS 5.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.8+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0), watchOS 1.0+ (deprecated 4.0)

```swift
var addressDictionary: [AnyHashable : Any]? { get }
```

## Discussion

The keys in this dictionary are those defined by the Address Book framework and used to access address information for a person. For a list of the strings that can be in this dictionary, see the “Address Property” constants in `ABPerson`.

You can format the contents of this dictionary to get a full address string as opposed to building the address yourself. To format the dictionary, use the [`ABCreateStringWithAddressDictionary(_:_:)`](../../addressbookui/abcreatestringwithaddressdictionary(____)~eb2b8a.md) function as described in `AddressBookUI Functions`.

## See Also

### Getting the associated contact details

- [`postalAddress`](postaladdress.md) — The postal address associated with the location, formatted for use with the Contacts framework. *(deprecated)*
