---
title: "init(rawValue:)"
path: /documentation/coreml/mlfeaturevalue/imageoption/init(rawvalue:)
url: https://developer.apple.com/documentation/coreml/mlfeaturevalue/imageoption/init(rawvalue:)
kind: init
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# init(rawValue:)

*Initializer*

Creates an image feature option key from a raw value string.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
init(rawValue: String)
```

## Parameters

- `rawValue`: A string that represents the name of the image feature option key.

## Discussion

Don’t use this initializer directly. Create an image option key with [`cropAndScale`](cropandscale.md) or [`cropRect`](croprect.md) instead.

## See Also

### Image option key initializers

- [`init(_:)`](init(__)~00a2b9.md) — Creates an image feature option key from a string.
