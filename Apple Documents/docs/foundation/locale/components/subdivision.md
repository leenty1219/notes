---
title: "subdivision"
path: /documentation/foundation/locale/components/subdivision
url: https://developer.apple.com/documentation/foundation/locale/components/subdivision
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# subdivision

*Instance Property*

The optional subdivision of the region used by this locale.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var subdivision: Locale.Subdivision?
```

## Discussion

Set this property to override the locale’s regional subdivision of [`region`](region.md).

This property corresponds to the `sd` key of the Unicode BCP 47 extension.

## See Also

### Specifying region components

- [`region`](region.md) — The region used by the locale.
- [`Locale.Region`](../region-swift.struct.md) — A type that represents a geographic region, for use in specifying a locale or language.
- [`Locale.Subdivision`](../subdivision-swift.struct.md) — A type that represents a subdivision of a region, such as a state in the US or a province in Canada.
- [`variant`](variant.md) — An optional variant used by the locale.
- [`Locale.Variant`](../variant-swift.struct.md) — A type that represents a locale’s language variant.
