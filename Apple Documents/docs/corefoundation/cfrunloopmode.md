---
title: "CFRunLoopMode"
path: /documentation/corefoundation/cfrunloopmode
url: https://developer.apple.com/documentation/corefoundation/cfrunloopmode
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopMode

*Structure*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFRunLoopMode
```

## Topics

### Type Properties

- [`commonModes`](cfrunloopmode/commonmodes.md) — Objects added to a run loop using this value as the mode are monitored by all run loop modes that have been declared as a member of the set of “common” modes with [`CFRunLoopAddCommonMode(_:_:)`](cfrunloopaddcommonmode(____)~7e6ca8.md).
- [`defaultMode`](cfrunloopmode/defaultmode.md) — Run loop mode that should be used when a thread is in its default, or idle, state, waiting for an event. This mode is used when the run loop is started with [`CFRunLoopRun()`](cfrunlooprun().md).

### Initializers

- [`init(_:)`](cfrunloopmode/init(__)~00a2b9.md)
- [`init(rawValue:)`](cfrunloopmode/init(rawvalue_)~856649.md)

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
- [`CFNotificationName`](cfnotificationname.md)
- [`CFNumberFormatterKey`](cfnumberformatterkey.md)
- [`CFStreamPropertyKey`](cfstreampropertykey.md)
- [`CFTypeRef`](cftyperef.md) — An untyped “generic” reference to any Core Foundation object.
