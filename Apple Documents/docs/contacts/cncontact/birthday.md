---
title: "birthday"
path: /documentation/contacts/cncontact/birthday
url: https://developer.apple.com/documentation/contacts/cncontact/birthday
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# birthday

*Instance Property*

A date component for the Gregorian birthday of the contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var birthday: DateComponents? { get }
```

## Discussion

Birthdays are represented by this property, whose values are the relevant properties of an [`NSDateComponents`](../../foundation/nsdatecomponents.md) object. Day and month components are required for this property, and year is optional. The calendar component can be `nil` or [`gregorian`](../../foundation/nscalendar/identifier/gregorian.md). All other date components are invalid and including them results in an [`NSError`](../../foundation/nserror.md) object that includes the key paths of the invalid components and the error code [`CNError.Code.validationConfigurationError`](../cnerror/code/validationconfigurationerror.md).

## See Also

### Getting Birthday Information

- [`nonGregorianBirthday`](nongregorianbirthday.md) — A date component for the non-Gregorian birthday of the contact.
- [`dates`](dates.md) — An array containing labeled Gregorian dates.
