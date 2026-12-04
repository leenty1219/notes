---
title: "identifier"
path: /documentation/contacts/cncontact/identifier
url: https://developer.apple.com/documentation/contacts/cncontact/identifier
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# identifier

*Instance Property*

A value that uniquely identifies a contact on the device.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var identifier: String { get }
```

## Discussion

It is recommended that you use the [`identifier`](identifier.md) when re-fetching the contact. An identifier can be persisted between the app launches. Note that this identifier only uniquely identifies the contact on the current device.

## See Also

### Identifying the Contact

- [`contactType`](contacttype.md) — An enum identifying the contact type.
- [`CNContactType`](../cncontacttype.md) — The types a contact can be.
