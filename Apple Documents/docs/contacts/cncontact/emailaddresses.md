---
title: "emailAddresses"
path: /documentation/contacts/cncontact/emailaddresses
url: https://developer.apple.com/documentation/contacts/cncontact/emailaddresses
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# emailAddresses

*Instance Property*

An array of labeled email addresses for the contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var emailAddresses: [CNLabeledValue<NSString>] { get }
```

## Discussion

This property is an array of [`CNLabeledValue`](../cnlabeledvalue.md) objects, each of which has a label and an [`NSString`](../../foundation/nsstring.md) that contains the email address.

## See Also

### Getting Addresses

- [`postalAddresses`](postaladdresses.md) — An array of labeled postal addresses for a contact.
- [`urlAddresses`](urladdresses.md) — An array of labeled URL addresses for a contact.
