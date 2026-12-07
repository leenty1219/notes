---
title: "dates"
path: /documentation/contacts/cncontact/dates
url: https://developer.apple.com/documentation/contacts/cncontact/dates
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# dates

*Instance Property*

An array containing labeled Gregorian dates.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var dates: [CNLabeledValue<NSDateComponents>] { get }
```

## Discussion

This property is an array of [`CNLabeledValue`](../cnlabeledvalue.md) objects, each of which has an [`NSString`](../../foundation/nsstring.md) label and [`NSDateComponents`](../../foundation/nsdatecomponents.md) value. You can use this property to store Gregorian dates such as anniversaries. Day and month components are required and year is optional. The calendar component can be `nil` or [`gregorian`](../../foundation/nscalendar/identifier/gregorian.md). All other date components are invalid and including them results in an [`NSError`](../../foundation/nserror.md) object that includes the key paths of the invalid components and the error code [`CNError.Code.validationConfigurationError`](../cnerror/code/validationconfigurationerror.md).

## See Also

### Getting Birthday Information

- [`birthday`](birthday.md) — A date component for the Gregorian birthday of the contact.
- [`nonGregorianBirthday`](nongregorianbirthday.md) — A date component for the non-Gregorian birthday of the contact.
