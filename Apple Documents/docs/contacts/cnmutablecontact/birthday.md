---
title: "birthday"
path: /documentation/contacts/cnmutablecontact/birthday
url: https://developer.apple.com/documentation/contacts/cnmutablecontact/birthday
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# birthday

*Instance Property*

A date component for the Gregorian birthday of the contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var birthday: DateComponents? { get set }
```

## Discussion

A Gregorian birthday can be displayed using this property, whose values are the relevant properties of an [`NSDateComponents`](../../foundation/nsdatecomponents.md) object. Day and month are required for this property, and year is optional. Calendar can be `nil` or Gregorian. All other date components are invalid.

## See Also

### Setting Birthday Information

- [`dates`](dates.md) — An array containing labeled Gregorian dates.
- [`nonGregorianBirthday`](nongregorianbirthday.md) — A date component for the non-Gregorian birthday of the contact.
