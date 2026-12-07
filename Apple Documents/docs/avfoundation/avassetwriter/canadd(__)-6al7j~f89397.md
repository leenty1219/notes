---
title: "canAdd(_:)"
path: /documentation/avfoundation/avassetwriter/canadd(_:)-6al7j
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/canadd(_:)-6al7j
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# canAdd(_:)

*Instance Method*

Determines whether the asset writer supports adding the input.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
func canAdd(_ input: AVAssetWriterInput) -> Bool
```

## Parameters

- `input`: The asset writer input to add.

## Return Value

[`true`](../../swift/true.md) if you can add the input to the asset writer; otherwise [`false`](../../swift/false.md).

## See Also

### Configuring inputs

- [`inputs`](inputs.md) — The inputs an asset writer contains.
- [`availableMediaTypes`](availablemediatypes.md) — The media types the asset writer supports adding as inputs.
- [`canApply(outputSettings:forMediaType:)`](canapply(outputsettings_formediatype_)~c7cd13.md) — Determines whether the output file format supports the output settings for a specific media type.
- [`add(_:)`](add(__)-4c4d0~8ba6fb.md) — Adds an input to an asset writer. *(deprecated)*
