---
title: "excludes(_:)"
path: /documentation/mapkit/mkaddressfilter/excludes(_:)
url: https://developer.apple.com/documentation/mapkit/mkaddressfilter/excludes(_:)
kind: method
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# excludes(_:)

*Instance Method*

Indicates whether options are excluded from filtering.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func excludes(_ options: MKAddressFilter.Options) -> Bool
```

## Parameters

- `options`: The filters to check for exclusion.

## Return Value

Returns `true` if the passed options are excluded from the filtering options; otherwise, `false`.

## Discussion

A filter includes or excludes a set of filter options. Use this method to query the filter instance for one or more options.

```swift
let filter = MKAddressFilter(including: [.locality,  .subLocality])
let result = filter.excludes(.postalCode)
```

The method returns `true` because `filter` doesn’t include [`PostalCode`](../../mapkitjs/addresscategory/postalcode.md).

## See Also

### Filtering results

- [`MKAddressFilter.Options`](options.md) — A structure that contains options for filtering results in a search.
- [`excludingAll`](excludingall.md) — A list of categories to exclude from a search.
- [`includingAll`](includingall.md) — A list of categories to include in a search.
- [`includes(_:)`](includes(__)~45cf49.md) — Indicates whether options are included for filtering.
