---
title: "stereoCameraBaseline"
path: /documentation/coremedia/cmformatdescription/extensions-swift.struct/key/stereocamerabaseline
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/extensions-swift.struct/key/stereocamerabaseline
kind: property
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# stereoCameraBaseline

*Type Property*

Indicates the distance between centers of the lenses of the camera system.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
@backDeployed(before: macOS 26.0, iOS 26.0, visionOS 26.0)
static var stereoCameraBaseline: CMFormatDescription.Extensions.Key { get }
```

## Discussion

The value is a CFNumber holding an unsigned 32-bit integer that is interpreted in micrometers or thousandths of a millimeter (e.g., 63123 is 63.123 millimeters). This property is optional and should only be specified if the distance is known.
