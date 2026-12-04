---
title: "MKError"
path: /documentation/mapkit/mkerror
url: https://developer.apple.com/documentation/mapkit/mkerror
kind: struct
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKError

*Structure*

Error constants for the MapKit framework.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
struct MKError
```

## Topics

### Error codes

- [`decodingFailed`](mkerror/decodingfailed.md) — GeoJSON decoding failed.
- [`directionsNotFound`](mkerror/directionsnotfound.md) — Directions to the specified location aren’t available.
- [`loadingThrottled`](mkerror/loadingthrottled.md) — The data didn’t load because data throttling is in effect.
- [`placemarkNotFound`](mkerror/placemarknotfound.md) — The framework couldn’t find the specified placemark.
- [`serverFailure`](mkerror/serverfailure.md) — The map server was unable to return the desired information.
- [`unknown`](mkerror/unknown.md) — An unknown error occurred.
- [`MKError.Code`](mkerror/code.md) — Error constants for the MapKit framework.

### Accessing error properties

- [`localizedDescription`](../swift/error/localizeddescription.md) — Retrieve the localized description for this error.
- [`errorDomain`](mkerror/errordomain.md) — The error domain.

## Relationships

### Conforms To

- [`CustomNSError`](../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`MKErrorDomain`](mkerrordomain.md) — The error domain for MapKit.
- [`MKError.Code`](mkerror/code.md) — Error constants for the MapKit framework.
