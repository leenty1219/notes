---
title: "uppercased(with:)"
path: /documentation/foundation/nsstring/uppercased(with:)
url: https://developer.apple.com/documentation/foundation/nsstring/uppercased(with:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# uppercased(with:)

*Instance Method*

Returns a version of the string with all letters converted to uppercase, taking into account the specified locale.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func uppercased(with locale: Locale?) -> String
```

## Parameters

- `locale`: The locale. For strings presented to users, pass the current locale ([[`NSLocale`](../nslocale.md) [`current`](../nslocale/current.md)]). To use the system locale, pass `nil`.

## Return Value

An uppercase string using the `locale`.

## See Also

### Changing Case

- [`lowercased`](lowercased.md) — A lowercase representation of the string.
- [`localizedLowercase`](localizedlowercase.md) — Returns a version of the string with all letters converted to lowercase, taking into account the current locale.
- [`lowercased(with:)`](lowercased(with_)~bd4f26.md) — Returns a version of the string with all letters converted to lowercase, taking into account the specified locale.
- [`uppercased`](uppercased.md) — An uppercase representation of the string.
- [`localizedUppercase`](localizeduppercase.md) — Returns a version of the string with all letters converted to uppercase, taking into account the current locale.
- [`capitalized`](capitalized.md) — A capitalized representation of the string.
- [`localizedCapitalized`](localizedcapitalized.md) — Returns a capitalized representation of the receiver using the current locale.
- [`capitalized(with:)`](capitalized(with_)~62e727.md) — Returns a capitalized representation of the receiver using the specified locale.
