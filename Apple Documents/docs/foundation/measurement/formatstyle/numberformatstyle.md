---
title: "numberFormatStyle"
path: /documentation/foundation/measurement/formatstyle/numberformatstyle
url: https://developer.apple.com/documentation/foundation/measurement/formatstyle/numberformatstyle
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# numberFormatStyle

*Instance Property*

The formatting of the measurement value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var numberFormatStyle: FloatingPointFormatStyle<Double>?
```

## Discussion

The `numberFormat` property specifies the formatting of the measurement value. You can customize the precision, grouping, and rounding mode of the measurement by creating a numeric number format style.

The following example shows a customized measurement format style that includes two decimal numbers and excludes separators:

```swift
let volume = Measurement<UnitVolume>(value: 2300, unit: .milliliters)
volume.formatted(.measurement(width: .abbreviated,
                              usage: .asProvided,
                              numberFormatStyle: .number
                                  .precision(.fractionLength(2))
                                  .grouping(.never))) // "2300.00 mL"
```

## See Also

### Modifying a measurement format style

- [`width`](width.md) — The width of the measurement unit.
- [`Measurement.FormatStyle.UnitWidth`](unitwidth.md) — Specifies the width of the unit, determining the textual representation.
- [`usage`](usage.md) — The intended purpose of the formatted measurement.
- [`hidesScaleName`](hidesscalename.md) — The visibility of the unit name of a temperature.
- [`locale`](locale.md) — The locale of the format style.
- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the measurement format style to use the specified locale.
