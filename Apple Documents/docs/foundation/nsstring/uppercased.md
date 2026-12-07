---
title: "uppercased"
path: /documentation/foundation/nsstring/uppercased
url: https://developer.apple.com/documentation/foundation/nsstring/uppercased
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# uppercased

*Instance Property*

An uppercase representation of the string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var uppercased: String { get }
```

## Discussion

This property performs the canonical (non-localized) mapping. It is suitable for programming operations that require stable results not depending on the current locale.

Case transformations aren’t guaranteed to be symmetrical or to produce strings of the same lengths as the originals. See [`lowercased`](lowercased.md) for an example.

> **Important**
>
>  When working with text that’s presented to the user, use [`localizedUppercase`](localizeduppercase.md) or [`uppercased(with:)`](uppercased(with_)~8bfb66.md) instead.

## See Also

### Changing Case

- [`lowercased`](lowercased.md) — A lowercase representation of the string.
- [`localizedLowercase`](localizedlowercase.md) — Returns a version of the string with all letters converted to lowercase, taking into account the current locale.
- [`lowercased(with:)`](lowercased(with_)~bd4f26.md) — Returns a version of the string with all letters converted to lowercase, taking into account the specified locale.
- [`localizedUppercase`](localizeduppercase.md) — Returns a version of the string with all letters converted to uppercase, taking into account the current locale.
- [`uppercased(with:)`](uppercased(with_)~8bfb66.md) — Returns a version of the string with all letters converted to uppercase, taking into account the specified locale.
- [`capitalized`](capitalized.md) — A capitalized representation of the string.
- [`localizedCapitalized`](localizedcapitalized.md) — Returns a capitalized representation of the receiver using the current locale.
- [`capitalized(with:)`](capitalized(with_)~62e727.md) — Returns a capitalized representation of the receiver using the specified locale.
