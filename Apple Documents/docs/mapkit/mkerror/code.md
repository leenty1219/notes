---
title: "MKError.Code"
path: /documentation/mapkit/mkerror/code
url: https://developer.apple.com/documentation/mapkit/mkerror/code
kind: enum
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKError.Code

*Enumeration*

Error constants for the MapKit framework.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
enum Code
```

## Topics

### Constants

- [`MKError.Code.decodingFailed`](code/decodingfailed.md) — GeoJSON decoding failed.
- [`MKError.Code.directionsNotFound`](code/directionsnotfound.md) — The framework couldn’t find the specified directions.
- [`MKError.Code.loadingThrottled`](code/loadingthrottled.md) — The data didn’t load because data throttling is in effect.
- [`MKError.Code.placemarkNotFound`](code/placemarknotfound.md) — The specified placemark could not be found.
- [`MKError.Code.serverFailure`](code/serverfailure.md) — The map server was unable to return the desired information.
- [`MKError.Code.unknown`](code/unknown.md) — An unknown error occurred.

### Initializers

- [`init(rawValue:)`](code/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`MKErrorDomain`](../mkerrordomain.md) — The error domain for MapKit.
- [`MKError`](../mkerror.md) — Error constants for the MapKit framework.
