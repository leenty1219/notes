---
title: "contactRelations"
path: /documentation/contacts/cncontact/contactrelations
url: https://developer.apple.com/documentation/contacts/cncontact/contactrelations
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# contactRelations

*Instance Property*

An array of labeled relations for the contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var contactRelations: [CNLabeledValue<CNContactRelation>] { get }
```

## Discussion

This property is an array of [`CNLabeledValue`](../cnlabeledvalue.md) objects, each of which has a label and a [`CNContactRelation`](../cncontactrelation.md) value. This property was previously known as related names.

## See Also

### Getting Related Information

- [`instantMessageAddresses`](instantmessageaddresses.md) — An array of labeled IM addresses for the contact.
