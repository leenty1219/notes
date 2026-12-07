---
title: "MKDirections.RoutePreference"
path: /documentation/mapkit/mkdirections/routepreference
url: https://developer.apple.com/documentation/mapkit/mkdirections/routepreference
kind: enum
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# MKDirections.RoutePreference

*Enumeration*

Options that modify how the framework selects routes when calculating directions.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum RoutePreference
```

## Topics

### Route selection options

- [`MKDirections.RoutePreference.any`](routepreference/any.md) — The option that specifies any available route.
- [`MKDirections.RoutePreference.avoid`](routepreference/avoid.md) — The option that requests the framework avoid certain routes.

### Initializers

- [`init(rawValue:)`](routepreference/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a directions object

- [`init(request:)`](init(request_)~c9c5d5.md) — Creates and returns a directions object using the specified request.
- [`MKDirections.Request`](request.md) — The start and end points of a route, along with the planned mode of transportation.
