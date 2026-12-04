---
title: "NSDate"
path: /documentation/foundation/nsdate
url: https://developer.apple.com/documentation/foundation/nsdate
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSDate

*Class*

A representation of a specific point in time, independent of any calendar or time zone.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSDate
```

## Mentioned in

- [Implementing Handoff in Your App](implementing-handoff-in-your-app.md)

## Overview

In Swift, use this type when you need reference semantics or other Foundation-specific behavior.

[`NSDate`](nsdate.md) objects encapsulate a single point in time, independent of any particular calendrical system or time zone. Date objects are immutable, representing an invariant time interval relative to an absolute reference date (00:00:00 UTC on 1 January 2001).

The [`NSDate`](nsdate.md) class provides methods for comparing dates, calculating the time interval between two dates, and creating a new date from a time interval relative to another date. [`NSDate`](nsdate.md) objects can be used in conjunction with [`DateFormatter`](dateformatter.md) objects to create localized representations of dates and times, as well as with [`NSCalendar`](nscalendar.md) objects to perform calendar arithmetic.

[`NSDate`](nsdate.md) is *toll-free bridged* with its Core Foundation counterpart, [`CFDate`](../corefoundation/cfdate.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information on toll-free bridging.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`Date`](date.md) structure, which bridges to the [`NSDate`](nsdate.md) class. For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

### Subclassing Notes

You might subclass [`NSDate`](nsdate.md) in order to make it easier to work with a particular calendrical system, or to work with date and time values with a finer temporal granularity.

#### Methods to Override and Other Requirements

If you want to subclass [`NSDate`](nsdate.md) to obtain behavior different than that provided by the private or public subclasses, you must:

- Declare a suitable instance variable to hold the date and time value (relative to an absolute reference date)
- Override the [`timeIntervalSinceReferenceDate`](nsdate/timeintervalsincereferencedate-swift.property.md) instance method to provide the correct date and time value based on your instance variable
- Override [`init(timeIntervalSinceReferenceDate:)`](nsdate/init(timeintervalsincereferencedate_)~51d617.md), one of the designated initializer methods
- If creating a subclass that represents a calendrical system, define methods that partition past and future periods into the units of this calendar
- Implement the methods required by the [`NSCopying`](nscopying.md) and [NSCoding](https://developer.apple.com/library/archive/documentation/Swift/Conceptual/BuildingCocoaApps/WritingSwiftClassesWithObjective-CBehavior.html#//apple_ref/doc/uid/TP40014216-CH5-ID152) protocols, because [`NSDate`](nsdate.md) adopts these protocols

#### Special Considerations

Your subclass may use a different reference date than the absolute reference date used by [`NSDate`](nsdate.md) (00:00:00 UTC on 1 January 2001). If it does, it must still use the absolute reference date in its implementations of the methods [`timeIntervalSinceReferenceDate`](nsdate/timeintervalsincereferencedate-swift.property.md) and [`init(timeIntervalSinceReferenceDate:)`](nsdate/init(timeintervalsincereferencedate_)~51d617.md). That is, the reference date referred to in the titles of these methods is the absolute reference date. If you do not use the absolute reference date in these methods, comparisons between [`NSDate`](nsdate.md) objects of your subclass and `NSDate` objects of a private subclass will not work.

## Topics

### Initializing a Date

- [`init()`](nsdate/init().md) — Returns a date object initialized to the current date and time.
- [`init(timeIntervalSinceNow:)`](nsdate/init(timeintervalsincenow_)~7a602a.md) — Returns a date object initialized relative to the current date and time by a given number of seconds.
- [`init(timeIntervalSinceReferenceDate:)`](nsdate/init(timeintervalsincereferencedate_)~51d617.md) — Returns a date object initialized relative to 00:00:00 UTC on 1 January 2001 by a given number of seconds.
- [`init(timeIntervalSince1970:)`](nsdate/init(timeintervalsince1970_)~d94a6b.md) — Returns a date object initialized relative to 00:00:00 UTC on 1 January 1970 by a given number of seconds.
- [`init(coder:)`](nsdate/init(coder_)~4dd5ba.md) — Returns a date object initialized from data in the given unarchiver.

### Getting Temporal Boundaries

- [`distantFuture`](nsdate/distantfuture.md) — A date object representing a date in the distant future.
- [`distantPast`](nsdate/distantpast.md) — A date object representing a date in the distant past.

### Retrieving the Current Date

- [`now`](nsdate/now.md) — The current date and time, as of the time of access.

### Comparing Dates

- [`isEqual(to:)`](nsdate/isequal(to_)~36f94a.md) — Returns a Boolean value that indicates whether a given object is a date that is exactly equal the receiver.
- [`earlierDate(_:)`](nsdate/earlierdate(__)~194597.md) — Returns the earlier of the receiver and another given date.
- [`laterDate(_:)`](nsdate/laterdate(__)~845193.md) — Returns the later of the receiver and another given date.
- [`compare(_:)`](nsdate/compare(__)~fdc881.md) — Indicates the temporal ordering of the receiver and another given date.

### Getting Time Intervals

- [`timeIntervalSince(_:)`](nsdate/timeintervalsince(__)~1125cb.md) — Returns the interval between the receiver and another given date.
- [`timeIntervalSinceNow`](nsdate/timeintervalsincenow.md) — The interval between the date object and the current date and time.
- [`timeIntervalSinceReferenceDate`](nsdate/timeintervalsincereferencedate-swift.property.md) — The interval between the date object and 00:00:00 UTC on 1 January 2001.
- [`timeIntervalSince1970`](nsdate/timeintervalsince1970.md) — The interval between the date object and 00:00:00 UTC on 1 January 1970.
- [`timeIntervalSinceReferenceDate`](nsdate/timeintervalsincereferencedate-swift.type.property.md) — The interval between 00:00:00 UTC on 1 January 2001 and the current date and time.
- [`NSTimeIntervalSince1970`](nstimeintervalsince1970.md) — The number of seconds from 1 January 1970 to the reference date, 1 January 2001.

### Adding Time Intervals

- [`addingTimeInterval(_:)`](nsdate/addingtimeinterval(__)~412366.md) — Returns a new date object that is set to a given number of seconds relative to the receiver.

### Describing Dates

- [`description`](nsdate/description.md) — A string representation of the date object.
- [`description(with:)`](nsdate/description(with_)~40f07a.md) — Returns a string representation of the date using the given locale.
- [`customPlaygroundQuickLook`](nsdate/customplaygroundquicklook.md) — A custom playground Quick Look for this object. *(deprecated)*

### Recognizing Notifications

- [`NSSystemClockDidChange`](nsnotification/name-swift.struct/nssystemclockdidchange.md) — A notification posted whenever the system clock is changed.

### Legacy Operations

- [`date(withNaturalLanguageString:)`](nsdate/date(withnaturallanguagestring_)~8b25e8.md) — Creates and returns a date object set to the date and time specified by a given string. *(deprecated)*
- [`date(withNaturalLanguageString:locale:)`](nsdate/date(withnaturallanguagestring_locale_)~42a18c.md) — Creates and returns a date object set to the date and time specified by a given string. *(deprecated)*
- [`date(with:)`](nsdate/date(with_)~2b7768.md) — Creates and returns a date object with a date and time value specified by a given string in the international string representation format (`YYYY-MM-DD HH:MM:SS ±HHMM`). *(deprecated)*
- [`init(string:)`](nsdate/init(string_)~61b880.md) — Returns a date object initialized with a date and time value specified by a given string in the international string representation format. *(deprecated)*
- [`addTimeInterval(_:)`](nsdate/addtimeinterval(__)~34a568.md) — Returns a new date object that is set to a given number of seconds relative to the receiver. *(deprecated)*
- [`date(withCalendarFormat:timeZone:)`](nsdate/date(withcalendarformat_timezone_)~40e791.md) — Converts the receiver to a calendar date with a given format string and time zone. *(deprecated)*
- [`description(withCalendarFormat:timeZone:locale:)`](nsdate/description(withcalendarformat_timezone_locale_)~88204f.md) — Returns a string representation of the date formatted as specified by given conversion specifiers. *(deprecated)*

### Initializers

- [`init(SRAbsoluteTime:)`](nsdate/init(srabsolutetime_)-886t8~d9e2b6.md)
- [`init(SRAbsoluteTime:)`](nsdate/init(srabsolutetime_)-9wpl1~0228d1.md)
- [`init(timeInterval:since:)`](nsdate/init(timeinterval_since_)~c7bd76.md) — Returns a date object initialized relative to another given date by a given number of seconds.

### Instance Properties

- [`srAbsoluteTime`](nsdate/srabsolutetime.md)

### Default Implementations

- [NSDate Implementations](nsdate/nsdate-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CKRecordValue`](../cloudkit/ckrecordvalue-c.protocol.md) — The protocol that provides strong type-checking for objects that the CloudKit framework stores on the server.
- [`CKRecordValueProtocol`](../cloudkit/ckrecordvalueprotocol.md) — A description of a CloudKit record value.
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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
