---
title: "init(formatDescription:)"
path: /documentation/avfoundation/avspatialvideoconfiguration-swift.struct/init(formatdescription:)
url: https://developer.apple.com/documentation/avfoundation/avspatialvideoconfiguration-swift.struct/init(formatdescription:)
kind: init
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# init(formatDescription:)

*Initializer*

Initializes an AVSpatialVideoConfiguration with a format description.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
init(formatDescription: CMFormatDescription)
```

## Parameters

- `formatDescription`: Format description to use to initialize the AVSpatialVideoConfiguration.

## Return Value

An instance of AVSpatialVideoConfiguration

## Discussion

The format description is not stored.

## See Also

### Creating a configuration

- [`init()`](init().md) — Initializes an AVSpatialVideoConfiguration instance with all the properties set to nil.
- [`nonSpatial`](nonspatial.md) — A non-spatial video configuration.
