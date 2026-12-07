---
title: "bounds"
path: /documentation/coreimage/cifeature/bounds
url: https://developer.apple.com/documentation/coreimage/cifeature/bounds
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+"
---

# bounds

*Instance Property*

The rectangle that holds discovered feature.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+

```swift
var bounds: CGRect { get }
```

## Discussion

The rectangle is in the coordinate system of the image.

## See Also

### Feature Properties

- [`type`](type.md) — The type of feature that was discovered.
