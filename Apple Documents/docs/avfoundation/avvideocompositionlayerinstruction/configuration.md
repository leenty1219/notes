---
title: "AVVideoCompositionLayerInstruction.Configuration"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/configuration
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/configuration
kind: struct
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AVVideoCompositionLayerInstruction.Configuration

*Structure*

Configurable properties for initializing a new AVVideoCompositionLayerInstruction instance.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
struct Configuration
```

## Topics

### Creating a configuration

- [`init(assetTrack:)`](configuration/init(assettrack_)~98dd38.md) — Creates a new video composition layer instruction for the given track.
- [`init(trackID:)`](configuration/init(trackid_)~95a326.md) — Creates a new video composition layer instruction for the given track ID.

### Configuring the crop rectangle

- [`setCropRectangle(_:at:)`](configuration/setcroprectangle(__at_)~c8ecc3.md) — Sets the crop rectangle value at a time within the time range of the instruction.
- [`addCropRectangleRamp(_:)`](configuration/addcroprectangleramp(__)~33b291.md) — Sets a crop rectangle ramp to apply during the specified time range.
- [`cropRectangleRamp(at:)`](configuration/croprectangleramp(at_)~b093a3.md) — Obtains the crop rectangle ramp that includes the specified time.

### Configuring the opacity

- [`setOpacity(_:at:)`](configuration/setopacity(__at_)~7661c0.md) — Sets the opacity value at a specific time within the time range of the instruction.
- [`addOpacityRamp(_:)`](configuration/addopacityramp(__)~40b867.md) — Sets an opacity ramp to apply during a specified time range.
- [`opacityRamp(at:)`](configuration/opacityramp(at_)~12c891.md) — Obtains the opacity ramp that includes a specified time.

### Configuring the transform

- [`setTransform(_:at:)`](configuration/settransform(__at_)~2d760b.md) — Sets the transform value at a time within the time range of the instruction.
- [`addTransformRamp(_:)`](configuration/addtransformramp(__)~b29e31.md) — Sets a transform ramp to apply during a given time range.
- [`transformRamp(at:)`](configuration/transformramp(at_)~4a5463.md) — Obtains the transform ramp that includes a specified time.

### Inspecting the configuration

- [`trackID`](configuration/trackid.md) — The track identifier of the source track to which the compositor will apply the instruction.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a layer instruction

- [`init(configuration:)`](init(configuration_)~7890ba.md) — Initialize an AVVideoCompositionLayerInstruction with a configuration.
