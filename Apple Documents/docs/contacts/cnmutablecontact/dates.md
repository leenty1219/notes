---
title: "dates"
path: /documentation/contacts/cnmutablecontact/dates
url: https://developer.apple.com/documentation/contacts/cnmutablecontact/dates
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# dates

*Instance Property*

An array containing labeled Gregorian dates.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var dates: [CNLabeledValue<NSDateComponents>] { get set }
```

## Discussion

This property is an array of [`CNLabeledValue`](../cnlabeledvalue.md) objects, each of which has an [`NSString`](../../foundation/nsstring.md) label and [`NSDateComponents`](../../foundation/nsdatecomponents.md) value. You can use this property to store Gregorian dates such as anniversaries. Day and month are required and year is optional. Calendar is `nil` or Gregorian. All other date components are invalid.

## See Also

### Setting Birthday Information

- [`nonGregorianBirthday`](nongregorianbirthday.md) — A date component for the non-Gregorian birthday of the contact.
- [`birthday`](birthday.md) — A date component for the Gregorian birthday of the contact.
