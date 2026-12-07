---
title: "decimal(explicitPositiveSign:)"
path: /documentation/os/oslogintegerformatting/decimal(explicitpositivesign:)
url: https://developer.apple.com/documentation/os/oslogintegerformatting/decimal(explicitpositivesign:)
kind: method
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# decimal(explicitPositiveSign:)

*Type Method*

Creates a decimal format with custom handling of the numerical sign.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
static func decimal(explicitPositiveSign: Bool = false) -> OSLogIntegerFormatting
```

## Parameters

- `explicitPositiveSign`: A Boolean value that indicates whether to display a plus (`+`) sign in front of positive integers.

## Return Value

A custom decimal format for integers.

## See Also

### Creating a Custom Integer Format

- [`decimal(explicitPositiveSign:minDigits:)`](decimal(explicitpositivesign_mindigits_)~e17d2c.md) — Creates a decimal format with custom handling of the numerical sign and the minimum number of digits.
- [`hex(explicitPositiveSign:includePrefix:uppercase:)`](hex(explicitpositivesign_includeprefix_uppercase_)~a8cd55.md) — Creates a custom hexidecimal format that displays the exact number of digits in the number.
- [`hex(explicitPositiveSign:includePrefix:uppercase:minDigits:)`](hex(explicitpositivesign_includeprefix_uppercase_mindigits_)~89243a.md) — Creates a custom hexidecimal format that includes a minimum number of digits.
- [`octal(explicitPositiveSign:includePrefix:uppercase:)`](octal(explicitpositivesign_includeprefix_uppercase_)~d73f95.md) — Creates a custom octal format that displays the exact number of digits in the number.
- [`octal(explicitPositiveSign:includePrefix:uppercase:minDigits:)`](octal(explicitpositivesign_includeprefix_uppercase_mindigits_)~db6677.md) — Creates a custom octal format that includes a minimum number of digits.
