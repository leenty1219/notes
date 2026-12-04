---
title: "add(_:)"
path: /documentation/avfoundation/avassetwriter/add(_:)-4c4d0
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/add(_:)-4c4d0
kind: method
module: AVFoundation
platforms: "iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# add(_:)

*Instance Method*

Adds an input to an asset writer.

**Availability:** iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func add(_ input: AVAssetWriterInput)
```

## Parameters

- `input`: A compatible asset writer input to add.

## Discussion

You can’t add inputs after asset writing begins.

## See Also

### Configuring inputs

- [`inputs`](inputs.md) — The inputs an asset writer contains.
- [`availableMediaTypes`](availablemediatypes.md) — The media types the asset writer supports adding as inputs.
- [`canApply(outputSettings:forMediaType:)`](canapply(outputsettings_formediatype_)~c7cd13.md) — Determines whether the output file format supports the output settings for a specific media type.
- [`canAdd(_:)`](canadd(__)-6al7j~f89397.md) — Determines whether the asset writer supports adding the input.
