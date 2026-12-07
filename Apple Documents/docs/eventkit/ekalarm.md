---
title: "EKAlarm"
path: /documentation/eventkit/ekalarm
url: https://developer.apple.com/documentation/eventkit/ekalarm
kind: class
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# EKAlarm

*Class*

A class that represents an alarm.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
class EKAlarm
```

## Overview

An [`EKAlarm`](ekalarm.md) object represents an alarm in Event Kit. Use the [`init(absoluteDate:)`](ekalarm/init(absolutedate_)~fa3982.md) and [`init(relativeOffset:)`](ekalarm/init(relativeoffset_)~d249a5.md) class methods to create an alarm and use the properties to set information about an alarm. In macOS Mountain Lion, you can specify an action to trigger when the alarm fires via the `emailAddress`, `soundName`, or `url` property.

## Topics

### Creating an Alarm

- [`init(absoluteDate:)`](ekalarm/init(absolutedate_)~fa3982.md) — Creates and returns an alarm with an absolute date.
- [`init(relativeOffset:)`](ekalarm/init(relativeoffset_)~d249a5.md) — Creates and returns an alarm with a relative offset.

### Accessing Alarm Dates

- [`absoluteDate`](ekalarm/absolutedate.md) — The absolute date for the alarm.
- [`relativeOffset`](ekalarm/relativeoffset.md) — The offset from the start of an event, at which the alarm fires.

### Setting GeoFence-based Alarms

- [`EKAlarmProximity`](ekalarmproximity.md) — A value indicating whether an alarm is triggered by entering or exiting a region.
- [`proximity`](ekalarm/proximity.md) — A value indicating how a location-based alarm is triggered.
- [`structuredLocation`](ekalarm/structuredlocation.md) — The location to trigger an alarm.

### Triggering Alarm Actions

- [`EKAlarmType`](ekalarmtype.md) — A value that specifies what type of action occurs when the alarm triggers.
- [`type`](ekalarm/type.md) — The type of action to trigger when the alarm fires.
- [`emailAddress`](ekalarm/emailaddress.md) — The recipient of an email to send when the alarm triggers.
- [`soundName`](ekalarm/soundname.md) — The name of the sound to play when the alarm triggers.

## Relationships

### Inherits From

- [`EKObject`](ekobject.md) — An abstract superclass for all EventKit classes that have persistent instances.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Alarms

- [Setting an alarm](setting-an-alarm.md) — Alert users of events and reminders with an alarm.
- [`EKStructuredLocation`](ekstructuredlocation.md) — `A` class that specifies a geofence to activate the alarm of a calendar item.
