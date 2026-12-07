---
title: "isDirectionsRequest(_:)"
path: /documentation/mapkit/mkdirections/request/isdirectionsrequest(_:)
url: https://developer.apple.com/documentation/mapkit/mkdirections/request/isdirectionsrequest(_:)
kind: method
module: MapKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isDirectionsRequest(_:)

*Type Method*

Returns a Boolean value that indicates whether the specified URL contains a directions request.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class func isDirectionsRequest(_ url: URL) -> Bool
```

## Parameters

- `url`: The URL the system provides  to your app.

## Return Value

[`true`](../../../swift/true.md) if the URL contains a directions request that your app needs to display to the user, or [`false`](../../../swift/false.md) if it doesn’t.

## See Also

### Related Documentation

- [Location and Maps Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/LocationAwarenessPG/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009497)

### Creating a directions request object

- [`init(contentsOfURL:)`](init(contentsofurl_)~9663fe.md) — Creates and returns a directions request object using the specified URL.
