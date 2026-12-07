---
title: "instantMessageAddresses"
path: /documentation/contacts/cnmutablecontact/instantmessageaddresses
url: https://developer.apple.com/documentation/contacts/cnmutablecontact/instantmessageaddresses
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# instantMessageAddresses

*Instance Property*

An array of labeled IM addresses for the contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var instantMessageAddresses: [CNLabeledValue<CNInstantMessageAddress>] { get set }
```

## Discussion

This property is an array of [`CNLabeledValue`](../cnlabeledvalue.md) objects, each of which has a label and a [`CNInstantMessageAddress`](../cninstantmessageaddress.md) value.

## See Also

### Relating Other Information to the Contact

- [`contactRelations`](contactrelations.md) — An array of labeled contact relations for the contact.
