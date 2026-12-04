---
title: "initWithFormatDescription:"
path: /documentation/avfoundation/avspatialvideoconfiguration-c.class/initwithformatdescription:
url: https://developer.apple.com/documentation/avfoundation/avspatialvideoconfiguration-c.class/initwithformatdescription:
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# initWithFormatDescription:

*Instance Method*

Initializes an AVSpatialVideoConfiguration with a format description.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
- (instancetype) initWithFormatDescription:(CMFormatDescriptionRef) formatDescription;
```

## Parameters

- `formatDescription`: Format description to use to initialize the AVSpatialVideoConfiguration.

## Return Value

An instance of AVSpatialVideoConfiguration

## Discussion

The format description is not stored.

## See Also

### Creating a configuration

- [`init`](init.md)
