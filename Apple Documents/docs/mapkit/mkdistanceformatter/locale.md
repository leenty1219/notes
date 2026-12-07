---
title: "locale"
path: /documentation/mapkit/mkdistanceformatter/locale
url: https://developer.apple.com/documentation/mapkit/mkdistanceformatter/locale
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# locale

*Instance Property*

The locale to use when formatting strings.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
var locale: Locale! { get set }
```

## Discussion

If you don’t specify an explicit locale, the formatter uses the user’s current locale information.

## See Also

### Specifying the format

- [`units`](units-swift.property.md) — The measuring system — imperial or metric — to use for units.
- [`MKDistanceFormatter.Units`](units-swift.enum.md) — Constants that reflect the type of units to use in the string.
- [`unitStyle`](unitstyle.md) — The preferred style for units.
- [`MKDistanceFormatter.DistanceUnitStyle`](distanceunitstyle.md) — Constants that indicate the format style to use for strings.
