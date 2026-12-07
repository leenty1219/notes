---
title: "locale"
path: /documentation/foundation/measurement/formatstyle/locale
url: https://developer.apple.com/documentation/foundation/measurement/formatstyle/locale
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# locale

*Instance Property*

The locale of the format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var locale: Locale
```

## Discussion

By default, the format style displays a measurement in the unit that `locale` specifies. The default value is [`autoupdatingCurrent`](../../locale/autoupdatingcurrent.md).

## See Also

### Modifying a measurement format style

- [`width`](width.md) — The width of the measurement unit.
- [`Measurement.FormatStyle.UnitWidth`](unitwidth.md) — Specifies the width of the unit, determining the textual representation.
- [`numberFormatStyle`](numberformatstyle.md) — The formatting of the measurement value.
- [`usage`](usage.md) — The intended purpose of the formatted measurement.
- [`hidesScaleName`](hidesscalename.md) — The visibility of the unit name of a temperature.
- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the measurement format style to use the specified locale.
