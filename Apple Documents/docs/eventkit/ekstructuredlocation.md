---
title: "EKStructuredLocation"
path: /documentation/eventkit/ekstructuredlocation
url: https://developer.apple.com/documentation/eventkit/ekstructuredlocation
kind: class
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# EKStructuredLocation

*Class*

`A` class that specifies a geofence to activate the alarm of a calendar item.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
class EKStructuredLocation
```

## Overview

Use [`init(title:)`](ekstructuredlocation/init(title_)~48e1fc.md) to create a new structured location, then set it to the [`structuredLocation`](ekalarm/structuredlocation.md) property of an [`EKAlarm`](ekalarm.md) object.

## Topics

### Creating Structured Locations

- [`init(title:)`](ekstructuredlocation/init(title_)~48e1fc.md) — Creates a new structured location with the specified title.
- [`init(mapItem:)`](ekstructuredlocation/init(mapitem_)~51d1d9.md) — Creates a new structured location with the specified map item.

### Accessing Structured Location Properties

- [`title`](ekstructuredlocation/title.md) — The title of the location.
- [`geoLocation`](ekstructuredlocation/geolocation.md) — The core location.
- [`radius`](ekstructuredlocation/radius.md) — A minimum distance from the core location that would trigger the alarm or reminder.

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
- [`EKAlarm`](ekalarm.md) — A class that represents an alarm.
