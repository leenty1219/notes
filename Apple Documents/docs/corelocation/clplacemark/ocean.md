---
title: "ocean"
path: /documentation/corelocation/clplacemark/ocean
url: https://developer.apple.com/documentation/corelocation/clplacemark/ocean
kind: property
module: Core Location
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# ocean

*Instance Property*

The name of the ocean associated with the placemark.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var ocean: String? { get }
```

## Discussion

For coordinates that lie over an ocean, this property contains the name of the ocean.

## See Also

### Getting landscape information

- [`inlandWater`](inlandwater.md) — The name of the inland water body associated with the placemark. *(deprecated)*
