---
title: "inlandWater"
path: /documentation/corelocation/clplacemark/inlandwater
url: https://developer.apple.com/documentation/corelocation/clplacemark/inlandwater
kind: property
module: Core Location
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# inlandWater

*Instance Property*

The name of the inland water body associated with the placemark.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var inlandWater: String? { get }
```

## Discussion

For coordinates that lie over an inland body of water, this property contains the name of that water body—the name of a lake, stream, river, or other waterway.

## See Also

### Getting landscape information

- [`ocean`](ocean.md) — The name of the ocean associated with the placemark. *(deprecated)*
