---
title: "CLGeocodeCompletionHandler"
path: /documentation/corelocation/clgeocodecompletionhandler
url: https://developer.apple.com/documentation/corelocation/clgeocodecompletionhandler
kind: typealias
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CLGeocodeCompletionHandler

*Type Alias*

A block to be called when a geocoding request is complete.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
typealias CLGeocodeCompletionHandler = ([CLPlacemark]?, (any Error)?) -> Void
```

## Discussion

Upon completion of a geocoding request, a block of this form is called to give you a chance to process the results. The parameters of this block are as follows:

- **`placemark`**: Contains an array of [`CLPlacemark`](clplacemark.md) objects. For most geocoding requests, this array should contain only one entry. However, forward-geocoding requests may return multiple placemark objects in situations where the specified address could not be resolved to a single location.

If the request was canceled or there was an error in obtaining the placemark information, this parameter is `nil`.

- **`error`**: Contains `nil` or an error object indicating why the placemark data was not returned. For a list of possible error codes, see [`CLError.Code`](clerror-swift.struct/code.md).

## See Also

### Reverse geocoding a location

- [`reverseGeocodeLocation(_:preferredLocale:completionHandler:)`](clgeocoder/reversegeocodelocation(__preferredlocale_completionhandler_)~99d672.md) — Submits a reverse-geocoding request for the specified location and locale. *(deprecated)*
- [`reverseGeocodeLocation(_:completionHandler:)`](clgeocoder/reversegeocodelocation(__completionhandler_)~822824.md) — Submits a reverse-geocoding request for the specified location. *(deprecated)*
