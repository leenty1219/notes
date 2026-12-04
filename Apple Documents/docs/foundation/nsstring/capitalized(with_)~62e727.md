---
title: "capitalized(with:)"
path: /documentation/foundation/nsstring/capitalized(with:)
url: https://developer.apple.com/documentation/foundation/nsstring/capitalized(with:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# capitalized(with:)

*Instance Method*

Returns a capitalized representation of the receiver using the specified locale.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func capitalized(with locale: Locale?) -> String
```

## Parameters

- `locale`: The locale. For strings presented to users, pass the current locale ([[`NSLocale`](../nslocale.md) [`current`](../nslocale/current.md)]). To use the system locale, pass `nil`.

## Return Value

A string with the first character from each word in the receiver changed to its corresponding uppercase value, and all remaining characters set to their corresponding lowercase values.

## Discussion

A capitalized string is a string with the first character in each word changed to its corresponding uppercase value, and all remaining characters set to their corresponding lowercase values. A “word” is any sequence of characters delimited by spaces, tabs, or line terminators (listed under [`getLineStart(_:end:contentsEnd:for:)`](getlinestart(__end_contentsend_for_)~ca0924.md)). Some common word delimiting punctuation isn’t considered, so this property may not generally produce the desired results for multiword strings.

Case transformations aren’t guaranteed to be symmetrical or to produce strings of the same lengths as the originals. See [`lowercased`](lowercased.md) for an example.

## See Also

### Changing Case

- [`lowercased`](lowercased.md) — A lowercase representation of the string.
- [`localizedLowercase`](localizedlowercase.md) — Returns a version of the string with all letters converted to lowercase, taking into account the current locale.
- [`lowercased(with:)`](lowercased(with_)~bd4f26.md) — Returns a version of the string with all letters converted to lowercase, taking into account the specified locale.
- [`uppercased`](uppercased.md) — An uppercase representation of the string.
- [`localizedUppercase`](localizeduppercase.md) — Returns a version of the string with all letters converted to uppercase, taking into account the current locale.
- [`uppercased(with:)`](uppercased(with_)~8bfb66.md) — Returns a version of the string with all letters converted to uppercase, taking into account the specified locale.
- [`capitalized`](capitalized.md) — A capitalized representation of the string.
- [`localizedCapitalized`](localizedcapitalized.md) — Returns a capitalized representation of the receiver using the current locale.
