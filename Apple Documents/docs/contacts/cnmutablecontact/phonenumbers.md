---
title: "phoneNumbers"
path: /documentation/contacts/cnmutablecontact/phonenumbers
url: https://developer.apple.com/documentation/contacts/cnmutablecontact/phonenumbers
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# phoneNumbers

*Instance Property*

An array of labeled phone numbers for a contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var phoneNumbers: [CNLabeledValue<CNPhoneNumber>] { get set }
```

## Discussion

This property is an array of [`CNLabeledValue`](../cnlabeledvalue.md) objects, each of which has a label and a [`CNPhoneNumber`](../cnphonenumber.md) value.
