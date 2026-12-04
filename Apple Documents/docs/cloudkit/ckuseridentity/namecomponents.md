---
title: "nameComponents"
path: /documentation/cloudkit/ckuseridentity/namecomponents
url: https://developer.apple.com/documentation/cloudkit/ckuseridentity/namecomponents
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# nameComponents

*Instance Property*

The user’s name.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var nameComponents: PersonNameComponents? { get }
```

## Discussion

You can use this property to construct the user’s name for display. Use the components with an instance of [`PersonNameComponentsFormatter`](../../foundation/personnamecomponentsformatter.md) to create a string representation for the current locale.

## See Also

### Accessing User Information

- [`userRecordID`](userrecordid.md) — The user record ID for the corresponding user record.
- [`contactIdentifiers`](contactidentifiers.md) — Identifiers that match contacts in the local Contacts database. *(deprecated)*
