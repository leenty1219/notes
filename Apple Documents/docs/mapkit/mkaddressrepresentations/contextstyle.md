---
title: "MKAddressRepresentations.ContextStyle"
path: /documentation/mapkit/mkaddressrepresentations/contextstyle
url: https://developer.apple.com/documentation/mapkit/mkaddressrepresentations/contextstyle
kind: enum
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# MKAddressRepresentations.ContextStyle

*Enumeration*

Values that describe the degree of disambiguation context to include in an address representation.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum ContextStyle
```

## Discussion

Use the [`MKAddressRepresentations.ContextStyle`](contextstyle.md) to configure the degree of disambiguation context to include in an address representation from [`MKAddressRepresentations`](../mkaddressrepresentations.md), such as including the region name with the city.

## Topics

### Creating a context style

- [`init(rawValue:)`](contextstyle/init(rawvalue_)~856649.md) — Initializes a context style with the raw value you provide.

### Available context styles

- [`MKAddressRepresentations.ContextStyle.automatic`](contextstyle/automatic.md) — The value that represents the automatic context style.
- [`MKAddressRepresentations.ContextStyle.short`](contextstyle/short.md) — The value that represents the short context style.
- [`MKAddressRepresentations.ContextStyle.full`](contextstyle/full.md) — The value that represents the full context style.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
