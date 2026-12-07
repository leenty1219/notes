---
title: "AVCaptureSession.Preset"
path: /documentation/avfoundation/avcapturesession/preset
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/preset
kind: struct
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# AVCaptureSession.Preset

*Structure*

Presets that define standard configurations for a capture session.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
struct Preset
```

## Discussion

Setting a [`sessionPreset`](sessionpreset.md) value provides a convenient way to configure a capture session for common use cases.

## Topics

### Quality levels

- [`high`](preset/high.md) — A preset suitable for capturing high-quality output.
- [`medium`](preset/medium.md) — A preset suitable for capturing medium-quality output.
- [`low`](preset/low.md) — A preset suitable for capturing low-quality output.

### Photo

- [`photo`](preset/photo.md) — A preset suitable for capturing high-resolution photo quality output.

### Manual configuration

- [`inputPriority`](preset/inputpriority.md) — A preset that doesn’t specify audio and video output settings for a capture session.

### High definition

- [`qHD960x540`](preset/qhd960x540.md) — A preset suitable for capturing quarter HD quality (960 x 540 pixel) video output.
- [`hd1280x720`](preset/hd1280x720.md) — A preset suitable for capturing 720p quality (1280 x 720 pixel) video output.
- [`hd1920x1080`](preset/hd1920x1080.md) — A preset suitable for capturing 1080p-quality (1920 x 1080 pixels) video output.
- [`hd4K3840x2160`](preset/hd4k3840x2160.md) — A preset suitable for capturing 2160p-quality (3840 x 2160 pixels) video output.

### VGA

- [`qvga320x240`](preset/qvga320x240.md) — A preset suitable for capturing 320 x 240 pixel video output.
- [`vga640x480`](preset/vga640x480.md) — A preset suitable for capturing VGA quality (640 x 480 pixel) video output.

### iFrame

- [`iFrame960x540`](preset/iframe960x540.md) — A preset suitable for capturing 960 x 540 quality iFrame H.264 video at about 30 Mbits/sec with AAC audio.
- [`iFrame1280x720`](preset/iframe1280x720.md) — A preset suitable for capturing 1280 x 720 quality iFrame H.264 video at about 40 Mbits/sec with AAC audio.

### CIF

- [`cif352x288`](preset/cif352x288.md) — A preset suitable for capturing CIF quality (352 x 288 pixel) video output.

### Initializers

- [`init(rawValue:)`](preset/init(rawvalue_)~856649.md) — Creates a preset with a string value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Setting a session preset

- [`canSetSessionPreset(_:)`](cansetsessionpreset(__)~a89108.md) — Determines whether you can configure a capture session with the specified preset.
- [`sessionPreset`](sessionpreset.md) — A preset value that indicates the quality level or bit rate of the output.
