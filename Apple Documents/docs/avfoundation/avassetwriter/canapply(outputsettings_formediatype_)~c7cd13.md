---
title: "canApply(outputSettings:forMediaType:)"
path: /documentation/avfoundation/avassetwriter/canapply(outputsettings:formediatype:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/canapply(outputsettings:formediatype:)
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# canApply(outputSettings:forMediaType:)

*Instance Method*

Determines whether the output file format supports the output settings for a specific media type.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
func canApply(outputSettings: [String : Any]?, forMediaType mediaType: AVMediaType) -> Bool
```

## Parameters

- `outputSettings`: The output settings to validate.
- `mediaType`: The media type to validate the output settings for.

## Return Value

[`true`](../../swift/true.md) if the format supports the output settings; otherwise, [`false`](../../swift/false.md).

## Discussion

Use this method to determine the compatibility of output settings for a particular media type. For example, video compression settings that specify H.264 compression aren’t compatible with file formats that don’t contain H.264-compressed video.

## See Also

### Configuring inputs

- [`inputs`](inputs.md) — The inputs an asset writer contains.
- [`availableMediaTypes`](availablemediatypes.md) — The media types the asset writer supports adding as inputs.
- [`canAdd(_:)`](canadd(__)-6al7j~f89397.md) — Determines whether the asset writer supports adding the input.
- [`add(_:)`](add(__)-4c4d0~8ba6fb.md) — Adds an input to an asset writer. *(deprecated)*
