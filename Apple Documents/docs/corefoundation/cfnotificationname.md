---
title: "CFNotificationName"
path: /documentation/corefoundation/cfnotificationname
url: https://developer.apple.com/documentation/corefoundation/cfnotificationname
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNotificationName

*Structure*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFNotificationName
```

## Topics

### Type Properties

- [`cfLocaleCurrentLocaleDidChange`](cfnotificationname/cflocalecurrentlocaledidchange.md) — Identifier for the notification sent if the current locale changes.
- [`cfTimeZoneSystemTimeZoneDidChange`](cfnotificationname/cftimezonesystemtimezonedidchange.md) — Name of the notification posted when the system time zone changes.

### Initializers

- [`init(_:)`](cfnotificationname/init(__)~00a2b9.md)
- [`init(rawValue:)`](cfnotificationname/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CFAllocatorTypeID`](cfallocatortypeid.md)
- [`CFCalendarIdentifier`](cfcalendaridentifier.md)
- [`CFDateFormatterKey`](cfdateformatterkey.md)
- [`CFErrorDomain`](cferrordomain.md)
- [`CFLocaleIdentifier`](cflocaleidentifier.md)
- [`CFLocaleKey`](cflocalekey.md)
- [`CFNumberFormatterKey`](cfnumberformatterkey.md)
- [`CFRunLoopMode`](cfrunloopmode.md)
- [`CFStreamPropertyKey`](cfstreampropertykey.md)
- [`CFTypeRef`](cftyperef.md) — An untyped “generic” reference to any Core Foundation object.
