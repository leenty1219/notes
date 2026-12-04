---
title: "init(contentsOfURL:)"
path: /documentation/mapkit/mkdirections/request/init(contentsofurl:)
url: https://developer.apple.com/documentation/mapkit/mkdirections/request/init(contentsofurl:)
kind: init
module: MapKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(contentsOfURL:)

*Initializer*

Creates and returns a directions request object using the specified URL.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init(contentsOfURL url: URL)
```

## Parameters

- `url`: The URL provided to your app.

## Return Value

An initialized directions request object.

## Discussion

You should use the [`isDirectionsRequest(_:)`](isdirectionsrequest(__)~22ce84.md) method to verify that the specified URL is of the correct format before calling this method to initialize the object.

## See Also

### Creating a directions request object

- [`isDirectionsRequest(_:)`](isdirectionsrequest(__)~22ce84.md) — Returns a Boolean value that indicates whether the specified URL contains a directions request.
