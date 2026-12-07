---
title: "NSCalendar.Identifier"
path: /documentation/foundation/nscalendar/identifier
url: https://developer.apple.com/documentation/foundation/nscalendar/identifier
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCalendar.Identifier

*Structure*

The supported calendar types.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Identifier
```

## Discussion

Use these identifiers to specify the kind of calendar. The Gregorian calendar is the calendar typically used in Europe, the Western Hemisphere, and elsewhere.

## Topics

### Initializers

- [`init(_:)`](identifier/init(__)~00a2b9.md)
- [`init(rawValue:)`](identifier/init(rawvalue_)~856649.md)

### Calendar identifiers

- [`gregorian`](identifier/gregorian.md) — Identifier for the Gregorian calendar.
- [`ISO8601`](identifier/iso8601.md) — Identifier for the ISO8601 calendar.
- [`bangla`](identifier/bangla.md)
- [`buddhist`](identifier/buddhist.md) — Identifier for the Buddhist calendar.
- [`chinese`](identifier/chinese.md) — Identifier for the Chinese calendar.
- [`coptic`](identifier/coptic.md) — Identifier for the Coptic calendar.
- [`dangi`](identifier/dangi.md)
- [`ethiopicAmeteAlem`](identifier/ethiopicametealem.md) — Identifier for the Ethiopic (Amete Alem) calendar.
- [`ethiopicAmeteMihret`](identifier/ethiopicametemihret.md) — Identifier for the Ethiopic (Amete Mihret) calendar.
- [`gujarati`](identifier/gujarati.md)
- [`hebrew`](identifier/hebrew.md) — Identifier for the Hebrew calendar.
- [`indian`](identifier/indian.md) — Identifier for the Indian calendar.
- [`islamic`](identifier/islamic.md) — Identifier for the Islamic calendar.
- [`islamicCivil`](identifier/islamiccivil.md) — Identifier for the Islamic civil calendar.
- [`islamicTabular`](identifier/islamictabular.md) — Identifier for a tabular Islamic calendar.
- [`islamicUmmAlQura`](identifier/islamicummalqura.md) — Identifier for the Islamic Umm al-Qura calendar.
- [`japanese`](identifier/japanese.md) — Identifier for the Japanese calendar.
- [`kannada`](identifier/kannada.md)
- [`malayalam`](identifier/malayalam.md)
- [`marathi`](identifier/marathi.md)
- [`odia`](identifier/odia.md)
- [`persian`](identifier/persian.md) — Identifier for the Persian calendar.
- [`republicOfChina`](identifier/republicofchina.md) — Identifier for the Republic of China calendar.
- [`tamil`](identifier/tamil.md)
- [`telugu`](identifier/telugu.md)
- [`vietnamese`](identifier/vietnamese.md)
- [`vikram`](identifier/vikram.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating and Initializing Calendars

- [`init(identifier:)`](init(identifier_)~f2299b.md) — Creates a new calendar specified by a given identifier.
- [`init(calendarIdentifier:)`](init(calendaridentifier_)~ad0360.md) — Initializes a calendar according to a given identifier.
