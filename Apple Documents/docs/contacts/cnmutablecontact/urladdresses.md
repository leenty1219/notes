---
title: "urlAddresses"
path: /documentation/contacts/cnmutablecontact/urladdresses
url: https://developer.apple.com/documentation/contacts/cnmutablecontact/urladdresses
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# urlAddresses

*Instance Property*

An array of labeled URL addresses for a contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var urlAddresses: [CNLabeledValue<NSString>] { get set }
```

## Discussion

This property is an array of [`CNLabeledValue`](../cnlabeledvalue.md) objects, each of which has a label and a [`NSString`](../../foundation/nsstring.md) value that contains the URL.

## See Also

### Setting Addresses

- [`postalAddresses`](postaladdresses.md) — An array of labeled postal addresses for a contact.
- [`emailAddresses`](emailaddresses.md) — An array of labeled email addresses for the contact.
