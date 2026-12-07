---
title: "init(placemark:)"
path: /documentation/corelocation/clplacemark/init(placemark:)
url: https://developer.apple.com/documentation/corelocation/clplacemark/init(placemark:)
kind: init
module: Core Location
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# init(placemark:)

*Initializer*

Initializes and returns a placemark object from another placemark object.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
init(placemark: CLPlacemark)
```

## Parameters

- `placemark`: The placemark object to use as the source of the data for the new object.

## Return Value

An initialized placemark object.

## Discussion

You can use this method to transfer information from one placemark object to another placemark object.
