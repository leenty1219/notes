---
title: "availableMediaTypes"
path: /documentation/avfoundation/avassetwriter/availablemediatypes
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/availablemediatypes
kind: property
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# availableMediaTypes

*Instance Property*

The media types the asset writer supports adding as inputs.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var availableMediaTypes: [AVMediaType] { get }
```

## Discussion

Use this property to determine the acceptable media types for the container file that the asset writer outputs.

## See Also

### Configuring inputs

- [`inputs`](inputs.md) — The inputs an asset writer contains.
- [`canApply(outputSettings:forMediaType:)`](canapply(outputsettings_formediatype_)~c7cd13.md) — Determines whether the output file format supports the output settings for a specific media type.
- [`canAdd(_:)`](canadd(__)-6al7j~f89397.md) — Determines whether the asset writer supports adding the input.
- [`add(_:)`](add(__)-4c4d0~8ba6fb.md) — Adds an input to an asset writer. *(deprecated)*
