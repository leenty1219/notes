---
title: "localizedString(forKey:)"
path: /documentation/contacts/cncontact/localizedstring(forkey:)
url: https://developer.apple.com/documentation/contacts/cncontact/localizedstring(forkey:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# localizedString(forKey:)

*Type Method*

Returns a string containing the localized contact property name.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func localizedString(forKey key: String) -> String
```

## Parameters

- `key`: A string containing the contact property key.

## Return Value

A localized string containing the contact property name.

## Discussion

This method returns a localized string for a contact property key. For example, the value of a Canadian `CNContactPostalAddressesKey` field would be “Postal Code”, while the value of a French one would be “Code Postal”.
