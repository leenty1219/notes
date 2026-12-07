---
title: "octal(explicitPositiveSign:includePrefix:uppercase:minDigits:)"
path: /documentation/os/oslogintegerformatting/octal(explicitpositivesign:includeprefix:uppercase:mindigits:)
url: https://developer.apple.com/documentation/os/oslogintegerformatting/octal(explicitpositivesign:includeprefix:uppercase:mindigits:)
kind: method
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# octal(explicitPositiveSign:includePrefix:uppercase:minDigits:)

*Type Method*

Creates a custom octal format that includes a minimum number of digits.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
static func octal(explicitPositiveSign: Bool = false, includePrefix: Bool = false, uppercase: Bool = false, minDigits: @autoclosure @escaping () -> Int) -> OSLogIntegerFormatting
```

## Parameters

- `explicitPositiveSign`: A Boolean value that indicates whether to display a plus (`+`) sign in front of positive integers.
- `includePrefix`: A Boolean that indicates whether to include a leading `0o` for octal numbers.
- `uppercase`: A Boolean value that indicates whether to uppercase numerals that are greater than 9.
- `minDigits`: The minimum number of digits to display for the octal value. If the number of digits in the octal number is less than this value, the logging system adds leading zeros.

## Return Value

A custom octal format for integers.

## See Also

### Creating a Custom Integer Format

- [`decimal(explicitPositiveSign:)`](decimal(explicitpositivesign_)~d0f0d4.md) — Creates a decimal format with custom handling of the numerical sign.
- [`decimal(explicitPositiveSign:minDigits:)`](decimal(explicitpositivesign_mindigits_)~e17d2c.md) — Creates a decimal format with custom handling of the numerical sign and the minimum number of digits.
- [`hex(explicitPositiveSign:includePrefix:uppercase:)`](hex(explicitpositivesign_includeprefix_uppercase_)~a8cd55.md) — Creates a custom hexidecimal format that displays the exact number of digits in the number.
- [`hex(explicitPositiveSign:includePrefix:uppercase:minDigits:)`](hex(explicitpositivesign_includeprefix_uppercase_mindigits_)~89243a.md) — Creates a custom hexidecimal format that includes a minimum number of digits.
- [`octal(explicitPositiveSign:includePrefix:uppercase:)`](octal(explicitpositivesign_includeprefix_uppercase_)~d73f95.md) — Creates a custom octal format that displays the exact number of digits in the number.
