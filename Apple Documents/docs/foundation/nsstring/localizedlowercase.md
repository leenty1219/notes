---
title: "localizedLowercase"
path: /documentation/foundation/nsstring/localizedlowercase
url: https://developer.apple.com/documentation/foundation/nsstring/localizedlowercase
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localizedLowercase

*Instance Property*

Returns a version of the string with all letters converted to lowercase, taking into account the current locale.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var localizedLowercase: String { get }
```

## Discussion

Case transformations aren’t guaranteed to be symmetrical or to produce strings of the same lengths as the originals. See [`lowercased`](lowercased.md) for an example.

## See Also

### Changing Case

- [`lowercased`](lowercased.md) — A lowercase representation of the string.
- [`lowercased(with:)`](lowercased(with_)~bd4f26.md) — Returns a version of the string with all letters converted to lowercase, taking into account the specified locale.
- [`uppercased`](uppercased.md) — An uppercase representation of the string.
- [`localizedUppercase`](localizeduppercase.md) — Returns a version of the string with all letters converted to uppercase, taking into account the current locale.
- [`uppercased(with:)`](uppercased(with_)~8bfb66.md) — Returns a version of the string with all letters converted to uppercase, taking into account the specified locale.
- [`capitalized`](capitalized.md) — A capitalized representation of the string.
- [`localizedCapitalized`](localizedcapitalized.md) — Returns a capitalized representation of the receiver using the current locale.
- [`capitalized(with:)`](capitalized(with_)~62e727.md) — Returns a capitalized representation of the receiver using the specified locale.
