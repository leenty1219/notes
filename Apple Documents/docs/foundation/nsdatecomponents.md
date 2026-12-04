---
title: "NSDateComponents"
path: /documentation/foundation/nsdatecomponents
url: https://developer.apple.com/documentation/foundation/nsdatecomponents
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSDateComponents

*Class*

An object that specifies a date or time in terms of units (such as year, month, day, hour, and minute) to be evaluated in a calendar system and time zone.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSDateComponents
```

## Overview

In Swift, this object bridges to [`DateComponents`](datecomponents.md); use [`NSDateComponents`](nsdatecomponents.md) when you need reference semantics or other Foundation-specific behavior.

[`NSDateComponents`](nsdatecomponents.md) encapsulates the components of a date in an extendable, object-oriented manner. It’s used to specify a date by providing the temporal components that make up a date and time: hour, minutes, seconds, day, month, year, and so on. You can also use it to specify a duration of time, for example, 5 hours and 16 minutes. An [`NSDateComponents`](nsdatecomponents.md) object is not required to define all the component fields. When a new instance of [`NSDateComponents`](nsdatecomponents.md) is created, the date components are set to [`NSDateComponentUndefined`](nsdatecomponentundefined.md).

> **Important**
>
>  An [`NSDateComponents`](nsdatecomponents.md) object is meaningless in itself; you need to know what calendar it is interpreted against, and you need to know whether the values are absolute values of the units, or quantities of the units.

An instance of [`NSDateComponents`](nsdatecomponents.md) is not responsible for answering questions about a date beyond the information with which it was initialized. For example, if you initialize one with May 4, 2017, its weekday is [`NSDateComponentUndefined`](nsdatecomponentundefined.md), not Thursday. To get the correct day of the week, you must create a suitable instance of [`NSCalendar`](nscalendar.md), create an [`NSDate`](nsdate.md) object using [`date(from:)`](nscalendar/date(from_)~6375df.md) and then use [`components(_:from:)`](nscalendar/components(__from_)~76f922.md) to retrieve the weekday—as illustrated in the following example.

**Swift**

```swift
let dateComponents = NSDateComponents()
dateComponents.day = 4
dateComponents.month = 5
dateComponents.year = 2017

if let gregorianCalendar = NSCalendar(calendarIdentifier: .gregorian),
    let date = gregorianCalendar.date(from: dateComponents as DateComponents) {
    let weekday = gregorianCalendar.component(.weekday, from: date)
    print(weekday) // 5, which corresponds to Thursday in the Gregorian Calendar
}

```

**Objective-C**

```objc
NSDateComponents *dateComponents = [[NSDateComponents alloc] init];
dateComponents.day = 4;
dateComponents.month = 5;
dateComponents.year = 2017;
 
NSCalendar *gregorianCalendar = [[NSCalendar alloc] initWithCalendarIdentifier:NSCalendarIdentifierGregorian];
NSDate *date = [gregorianCalendar dateFromComponents:dateComponents];
 
NSInteger weekday = [gregorianCalendar component:NSCalendarUnitWeekday fromDate:date];
NSLog(@"%d", weekday); // 5, which corresponds to Thursday in the Gregorian Calendar
```

For more details, see [Calendars, Date Components, and Calendar Units](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DatesAndTimes/Articles/dtCalendars.html#//apple_ref/doc/uid/TP40003470) in [Date and Time Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DatesAndTimes/DatesAndTimes.html#//apple_ref/doc/uid/10000039i).

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`DateComponents`](datecomponents.md) structure, which bridges to the [`NSDateComponents`](nsdatecomponents.md) class. For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Setting a Calendar and Time Zone

- [`calendar`](nsdatecomponents/calendar.md) — The calendar used to interpret the date components.
- [`timeZone`](nsdatecomponents/timezone.md) — The time zone used to interpret the date components.

### Validating a Date

- [`isValidDate`](nsdatecomponents/isvaliddate.md) — A Boolean value that indicates whether the current combination of properties represents a date which exists in the current calendar.
- [`isValidDate(in:)`](nsdatecomponents/isvaliddate(in_)~d37650.md) — Returns a Boolean value that indicates whether the current combination of properties represents a date which exists in the specified calendar.
- [`date`](nsdatecomponents/date.md) — The date calculated from the current components using the stored calendar.
- [Undefined Components](1430344-undefined-components.md) — Constants that denote that the value of a date component is undefined.

### Accessing Years and Months

- [`era`](nsdatecomponents/era.md) — The number of eras.
- [`year`](nsdatecomponents/year.md) — The number of years.
- [`yearForWeekOfYear`](nsdatecomponents/yearforweekofyear.md) — The ISO 8601 week-numbering year.
- [`quarter`](nsdatecomponents/quarter.md) — The number of quarters.
- [`month`](nsdatecomponents/month.md) — The number of months.
- [`isLeapMonth`](nsdatecomponents/isleapmonth.md) — A Boolean value that indicates whether the month is a leap month.

### Accessing Weeks and Days

- [`weekday`](nsdatecomponents/weekday.md) — The number of the weekdays.
- [`weekdayOrdinal`](nsdatecomponents/weekdayordinal.md) — The ordinal number of weekdays.
- [`weekOfMonth`](nsdatecomponents/weekofmonth.md) — The week number of the months.
- [`weekOfYear`](nsdatecomponents/weekofyear.md) — The ISO 8601 week date of the year.
- [`day`](nsdatecomponents/day.md) — The number of days.
- [`week()`](nsdatecomponents/week().md) — Returns the number of weeks. *(deprecated)*
- [`setWeek(_:)`](nsdatecomponents/setweek(__)~f5769b.md) — Sets the number of weeks. *(deprecated)*

### Accessing Hours and Seconds

- [`hour`](nsdatecomponents/hour.md) — The number of hour units for the receiver.
- [`minute`](nsdatecomponents/minute.md) — The number of minute units for the receiver.
- [`second`](nsdatecomponents/second.md) — The number of second units for the receiver.
- [`nanosecond`](nsdatecomponents/nanosecond.md) — The number of nanosecond units for the receiver.

### Accessing Components as Calendrical Units

- [`value(forComponent:)`](nsdatecomponents/value(forcomponent_)~7001dc.md) — Returns the value for a given calendar unit.
- [`setValue(_:forComponent:)`](nsdatecomponents/setvalue(__forcomponent_)~a21176.md) — Sets a value for a given calendar unit.
- [`NSCalendar.Unit`](nscalendar/unit.md) — Calendrical units such as year, month, day and hour.

### Initializers

- [`init(coder:)`](nsdatecomponents/init(coder_)~4dd5ba.md)

### Instance Properties

- [`dayOfYear`](nsdatecomponents/dayofyear.md) — The day of the year value of the date components.
- [`isRepeatedDay`](nsdatecomponents/isrepeatedday.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
