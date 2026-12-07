---
title: "postalAddresses"
path: /documentation/contacts/cnmutablecontact/postaladdresses
url: https://developer.apple.com/documentation/contacts/cnmutablecontact/postaladdresses
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# postalAddresses

*Instance Property*

An array of labeled postal addresses for a contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var postalAddresses: [CNLabeledValue<CNPostalAddress>] { get set }
```

## Discussion

This property is an array of [`CNLabeledValue`](../cnlabeledvalue.md) objects, each of which has a label and a [`CNPostalAddress`](../cnpostaladdress.md) value.

## See Also

### Setting Addresses

- [`emailAddresses`](emailaddresses.md) — An array of labeled email addresses for the contact.
- [`urlAddresses`](urladdresses.md) — An array of labeled URL addresses for a contact.
