---
title: "exponential(precision:explicitPositiveSign:uppercase:)"
path: /documentation/os/oslogfloatformatting/exponential(precision:explicitpositivesign:uppercase:)
url: https://developer.apple.com/documentation/os/oslogfloatformatting/exponential(precision:explicitpositivesign:uppercase:)
kind: method
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# exponential(precision:explicitPositiveSign:uppercase:)

*Type Method*

Creates a custom exponential format with the specified precision value.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
static func exponential(precision: @autoclosure @escaping () -> Int, explicitPositiveSign: Bool = false, uppercase: Bool = false) -> OSLogFloatFormatting
```

## Parameters

- `precision`: The maximum number of digits to display to the right of the decimal point.
- `explicitPositiveSign`: A Boolean value that indicates whether to display a plus (`+`) sign in front of positive numbers.
- `uppercase`: A Boolean value that indicates whether to uppercase letters that are part of the floating-point number. For example, it determines the capitalization of the exponent indicator `e` in the number `1.0e9`, or the letters in special values such as `NaN` and `Inf`.

## Return Value

A custom exponential format for floating-point numbers.

## See Also

### Creating a Custom Formatting Object

- [`exponential(explicitPositiveSign:uppercase:)`](exponential(explicitpositivesign_uppercase_)~b3d752.md) — Creates a custom exponential format with a system-determined precision value.
- [`fixed(explicitPositiveSign:uppercase:)`](fixed(explicitpositivesign_uppercase_)~d2b367.md) — Creates a custom fixed-point format with a system-determined precision value.
- [`fixed(precision:explicitPositiveSign:uppercase:)`](fixed(precision_explicitpositivesign_uppercase_)~4577ff.md) — Creates a custom fixed-point format with the specified precision value.
- [`hex(explicitPositiveSign:uppercase:)`](hex(explicitpositivesign_uppercase_)~d018f7.md) — Creates a custom hexadecimal format.
- [`hybrid(explicitPositiveSign:uppercase:)`](hybrid(explicitpositivesign_uppercase_)~036b07.md) — Creates a custom hybrid format with a system-determined precision value.
- [`hybrid(precision:explicitPositiveSign:uppercase:)`](hybrid(precision_explicitpositivesign_uppercase_)~ca9818.md) — Creates a custom hybrid format with the precision value.
