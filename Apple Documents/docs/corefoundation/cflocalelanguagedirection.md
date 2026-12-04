---
title: "CFLocaleLanguageDirection"
path: /documentation/corefoundation/cflocalelanguagedirection
url: https://developer.apple.com/documentation/corefoundation/cflocalelanguagedirection
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFLocaleLanguageDirection

*Enumeration*

These constants describe the text direction for a language. They are returned by the functions [`CFLocaleGetLanguageCharacterDirection(_:)`](cflocalegetlanguagecharacterdirection(__)~aabd56.md) and [`CFLocaleGetLanguageLineDirection(_:)`](cflocalegetlanguagelinedirection(__)~b1211c.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFLocaleLanguageDirection
```

## Topics

### Constants

- [`CFLocaleLanguageDirection.unknown`](cflocalelanguagedirection/unknown.md)
- [`CFLocaleLanguageDirection.leftToRight`](cflocalelanguagedirection/lefttoright.md)
- [`CFLocaleLanguageDirection.rightToLeft`](cflocalelanguagedirection/righttoleft.md)
- [`CFLocaleLanguageDirection.topToBottom`](cflocalelanguagedirection/toptobottom.md)
- [`CFLocaleLanguageDirection.bottomToTop`](cflocalelanguagedirection/bottomtotop.md)

### Initializers

- [`init(rawValue:)`](cflocalelanguagedirection/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [Locale Property Keys](locale-property-keys.md) — Predefined locale keys used to get property values.
- [Locale Calendar Identifiers](locale-calendar-identifiers.md) — Predefined locale keys used to get calendar values—values for `kCFLocaleCalendarIdentifier`.
- [Locale Change Notification](locale-change-notification.md) — Identifier for notification sent if the current locale changes.
