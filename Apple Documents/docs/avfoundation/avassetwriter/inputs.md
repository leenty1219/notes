---
title: "inputs"
path: /documentation/avfoundation/avassetwriter/inputs
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/inputs
kind: property
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# inputs

*Instance Property*

The inputs an asset writer contains.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var inputs: [AVAssetWriterInput] { get }
```

## See Also

### Configuring inputs

- [`availableMediaTypes`](availablemediatypes.md) — The media types the asset writer supports adding as inputs.
- [`canApply(outputSettings:forMediaType:)`](canapply(outputsettings_formediatype_)~c7cd13.md) — Determines whether the output file format supports the output settings for a specific media type.
- [`canAdd(_:)`](canadd(__)-6al7j~f89397.md) — Determines whether the asset writer supports adding the input.
- [`add(_:)`](add(__)-4c4d0~8ba6fb.md) — Adds an input to an asset writer. *(deprecated)*
