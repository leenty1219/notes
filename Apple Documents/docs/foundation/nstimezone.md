---
title: "NSTimeZone"
path: /documentation/foundation/nstimezone
url: https://developer.apple.com/documentation/foundation/nstimezone
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSTimeZone

*Class*

Information about standard time conventions associated with a specific geopolitical region.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSTimeZone
```

## Overview

In Swift, this type bridges to [`TimeZone`](timezone.md); use [`NSTimeZone`](nstimezone.md) when you need reference semantics or other Foundation-specific behavior.

Time zones represent the standard time policies for a geopolitical region. Time zones have identifiers like “America/Los_Angeles” and can also be identified by abbreviations, such as PST for Pacific Standard Time. You can create time zone objects by ID with [`init(name:)`](nstimezone/init(name_)~532708.md) and by abbreviation with [`init(abbreviation:)`](nstimezone/init(abbreviation_)~7c0364.md).

> **Note**
>
>  Time zone database entries such as “America/Los_Angeles” are IDs, not names. An example of a time zone name is “Pacific Daylight Time”. Although many [`NSTimeZone`](nstimezone.md) symbols include the word “name”, they actually refer to IDs.

Time zones can also represent a temporal offset—either plus or minus—from Greenwich Mean Time (GMT). For example, the temporal offset of Pacific Standard Time is 8 hours behind Greenwich Mean Time (GMT-8). You can create time zone objects with a temporal offset by using [`init(forSecondsFromGMT:)`](nstimezone/init(forsecondsfromgmt_)~735205.md).

You typically work with system time zones rather than creating time zones by identifier or by offset. The [`system`](nstimezone/system.md) class property returns the time zone currently used by the system, if known. This value is cached once the property is accessed and doesn’t reflect any system time zone changes until you call the [`resetSystemTimeZone()`](nstimezone/resetsystemtimezone().md) method. The [`local`](nstimezone/local.md) class property returns an autoupdating proxy object that always returns the current time zone used by the system. You can also set the [`default`](nstimezone/default.md) class property to make your app run as if it were in a different time zone than the system.

> **Tip**
>
>  You can’t use [`NSTimeZone`](nstimezone.md) APIs to change the time zone of the device or of other apps.

[`NSTimeZone`](nstimezone.md) is *toll-free bridged* with its Core Foundation counterpart, [`CFTimeZone`](../corefoundation/cftimezone.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information on toll-free bridging.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`TimeZone`](timezone.md) structure, which bridges to the [`NSTimeZone`](nstimezone.md) class. For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Working with System Time Zones

- [`local`](nstimezone/local.md) — An object that tracks the current system time zone.
- [`system`](nstimezone/system.md) — The time zone currently used by the system.
- [`resetSystemTimeZone()`](nstimezone/resetsystemtimezone().md) — Clears any time zone value cached for the [`system`](nstimezone/system.md) property.
- [`default`](nstimezone/default.md) — The default time zone for the current app.

### Creating Time Zones

- [`init(name:)`](nstimezone/init(name_)~532708.md) — Returns a time zone initialized with a given identifier.
- [`init(name:data:)`](nstimezone/init(name_data_)~c90e9f.md) — Initializes a time zone with a given identifier and time zone data.
- [`init(abbreviation:)`](nstimezone/init(abbreviation_)~7c0364.md) — Returns the time zone object identified by a given abbreviation.
- [`init(forSecondsFromGMT:)`](nstimezone/init(forsecondsfromgmt_)~735205.md) — Returns a time zone object offset from Greenwich Mean Time by a given number of seconds.
- [`knownTimeZoneNames`](nstimezone/knowntimezonenames.md) — Returns an array of strings listing the IDs of all the time zones known to the system.
- [`abbreviationDictionary`](nstimezone/abbreviationdictionary.md) — Returns a dictionary holding the mappings of time zone abbreviations to time zone names.

### Getting Time Zone Information

- [`name`](nstimezone/name.md) — The geopolitical region ID that identifies the receiver.
- [`abbreviation`](nstimezone/abbreviation.md) — The abbreviation for the receiver, such as “EDT” (Eastern Daylight Time).
- [`abbreviation(for:)`](nstimezone/abbreviation(for_)~c669c5.md) — Returns the abbreviation for the receiver at a given date.
- [`secondsFromGMT`](nstimezone/secondsfromgmt.md) — The current difference in seconds between the receiver and Greenwich Mean Time.
- [`secondsFromGMT(for:)`](nstimezone/secondsfromgmt(for_)~4d1e2f.md) — Returns the difference in seconds between the receiver and Greenwich Mean Time at a given date.
- [`data`](nstimezone/data.md) — The data that stores the information used by the receiver.
- [`timeZoneDataVersion`](nstimezone/timezonedataversion.md) — Returns the time zone data version.
- [`NSTimeZone.NameStyle`](nstimezone/namestyle.md) — Constants you use to specify a style when presenting time zone names.

### Working with Daylight Savings

- [`isDaylightSavingTime`](nstimezone/isdaylightsavingtime.md) — A Boolean value that indicates whether the receiver is currently using daylight saving time.
- [`isDaylightSavingTime(for:)`](nstimezone/isdaylightsavingtime(for_)~60ae91.md) — Indicates whether the receiver uses daylight saving time on a given date.
- [`daylightSavingTimeOffset`](nstimezone/daylightsavingtimeoffset.md) — The current daylight saving time offset of the receiver.
- [`daylightSavingTimeOffset(for:)`](nstimezone/daylightsavingtimeoffset(for_)~3c8cc8.md) — Returns the daylight saving time offset for a given date.
- [`nextDaylightSavingTimeTransition`](nstimezone/nextdaylightsavingtimetransition.md) — The date of the next daylight saving time transition for the receiver.
- [`nextDaylightSavingTimeTransition(after:)`](nstimezone/nextdaylightsavingtimetransition(after_)~c55969.md) — Returns the next daylight saving time transition after a given date.

### Comparing Time Zones

- [`isEqual(to:)`](nstimezone/isequal(to_)~36f94a.md) — Indicates whether the receiver has the same name and data as the specified time zone.

### Describing Time Zones

- [`localizedName(_:locale:)`](nstimezone/localizedname(__locale_)~2883f1.md) — Returns the localized name of the time zone.
- [`description`](nstimezone/description.md) — A textual description of the time zone including the name, abbreviation, offset from GMT, and whether or not daylight saving time is currently in effect.

### Recognizing Notifications

- [`NSSystemTimeZoneDidChange`](nsnotification/name-swift.struct/nssystemtimezonedidchange.md) — A notification posted when the time zone changes.

### Initializers

- [`init(coder:)`](nstimezone/init(coder_)~4dd5ba.md)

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
