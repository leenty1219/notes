---
title: "MKLocalSearchCompleter.FilterType"
path: /documentation/mapkit/mklocalsearchcompleter/filtertype-swift.enum
url: https://developer.apple.com/documentation/mapkit/mklocalsearchcompleter/filtertype-swift.enum
kind: enum
module: MapKit
platforms: "iOS 9.3+ (deprecated 13.0), iPadOS 9.3+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.11.4+ (deprecated 10.15), tvOS 9.2+ (deprecated 13.0)"
---

# MKLocalSearchCompleter.FilterType

*Enumeration*

Constants indicating the types of search completions to return.

**Availability:** iOS 9.3+ (deprecated 13.0), iPadOS 9.3+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.11.4+ (deprecated 10.15), tvOS 9.2+ (deprecated 13.0)

```swift
enum FilterType
```

## Topics

### Constants

- [`MKLocalSearchCompleter.FilterType.locationsAndQueries`](filtertype-swift.enum/locationsandqueries.md) — Points of interest and query suggestions. Specify this value when you want both map-based points of interest and common query terms used to find locations. For example, the search string `cof` yields a completion for *coffee*. *(deprecated)*
- [`MKLocalSearchCompleter.FilterType.locationsOnly`](filtertype-swift.enum/locationsonly.md) — Points of interest only. Specify this value when you want the search string to yield completions that correspond to a specific point-of-interest on the map. *(deprecated)*
- [`MKLocalSearchCompleter.FilterType.locationsAndQueries`](filtertype-swift.enum/locationsandqueries.md) — Points of interest and query suggestions. Specify this value when you want both map-based points of interest and common query terms used to find locations. For example, the search string `cof` yields a completion for *coffee*. *(deprecated)*
- [`MKLocalSearchCompleter.FilterType.locationsOnly`](filtertype-swift.enum/locationsonly.md) — Points of interest only. Specify this value when you want the search string to yield completions that correspond to a specific point-of-interest on the map. *(deprecated)*

### Initializers

- [`init(rawValue:)`](filtertype-swift.enum/init(rawvalue_)~856649.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enumerations

- [`MKMapType`](../mkmaptype.md) — The type of map to display. *(deprecated)*
- [`MKPinAnnotationColor`](../mkpinannotationcolor.md) — The supported colors for pin annotations. *(deprecated)*
