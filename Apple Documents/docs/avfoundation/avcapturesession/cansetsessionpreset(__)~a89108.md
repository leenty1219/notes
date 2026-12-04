---
title: "canSetSessionPreset(_:)"
path: /documentation/avfoundation/avcapturesession/cansetsessionpreset(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/cansetsessionpreset(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# canSetSessionPreset(_:)

*Instance Method*

Determines whether you can configure a capture session with the specified preset.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
func canSetSessionPreset(_ preset: AVCaptureSession.Preset) -> Bool
```

## Parameters

- `preset`: A preset value to test.

## Return Value

[`true`](../../swift/true.md) if the capture session supports the preset; otherwise, [`false`](../../swift/false.md).

## Discussion

Use this method to determine whether the capture session, in its current I/O configuration, supports a particular preset. You can only set a preset that returns [`true`](../../swift/true.md) as the capture session’s [`sessionPreset`](sessionpreset.md) property value.

## See Also

### Setting a session preset

- [`AVCaptureSession.Preset`](preset.md) — Presets that define standard configurations for a capture session.
- [`sessionPreset`](sessionpreset.md) — A preset value that indicates the quality level or bit rate of the output.
