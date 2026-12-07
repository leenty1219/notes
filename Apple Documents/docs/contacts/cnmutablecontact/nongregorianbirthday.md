---
title: "nonGregorianBirthday"
path: /documentation/contacts/cnmutablecontact/nongregorianbirthday
url: https://developer.apple.com/documentation/contacts/cnmutablecontact/nongregorianbirthday
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# nonGregorianBirthday

*Instance Property*

A date component for the non-Gregorian birthday of the contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var nonGregorianBirthday: DateComponents? { get set }
```

## Discussion

A non-Gregorian birthday such as Lunisolar birthdays can be displayed using this property, whose values are the relevant properties of an [`NSDateComponents`](../../foundation/nsdatecomponents.md) object. Day and month are required; [`year`](../../foundation/nsdatecomponents/year.md) and [`isLeapMonth`](../../foundation/nsdatecomponents/isleapmonth.md) are optional. The calendar property is also required and must be non-Gregorian. Some supported calendars are Buddhist, Chinese, or Islamic. All other date components are invalid.

## See Also

### Setting Birthday Information

- [`dates`](dates.md) — An array containing labeled Gregorian dates.
- [`birthday`](birthday.md) — A date component for the Gregorian birthday of the contact.
