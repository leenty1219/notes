---
title: "handleIdentifier"
path: /documentation/corespotlight/csperson/handleidentifier
url: https://developer.apple.com/documentation/corespotlight/csperson/handleidentifier
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# handleIdentifier

*Instance Property*

A key that identifies the type of contact property represented by the person object’s handle.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var handleIdentifier: String { get }
```

## Discussion

The value of this property is a [`CNContact`](../../contacts/cncontact.md) property key, such as [`CNContactPhoneNumbersKey`](../../contacts/cncontactphonenumberskey.md) or [`CNContactEmailAddressesKey`](../../contacts/cncontactemailaddresseskey.md).

## See Also

### Accessing person properties

- [`contactIdentifier`](contactidentifier.md) — The identifier for the contact associated with the person.
- [`displayName`](displayname.md) — A display name for the person.
- [`handles`](handles.md) — An array of contact handles related to the person.
