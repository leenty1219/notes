---
title: "worldTrackingLimitations"
path: /documentation/swiftui/environmentvalues/worldtrackinglimitations
url: https://developer.apple.com/documentation/swiftui/environmentvalues/worldtrackinglimitations
kind: property
module: SwiftUI
platforms: "macOS 26.0+, visionOS 2.0+"
---

# worldTrackingLimitations

*Instance Property*

The current limitations of the device tracking the user’s surroundings.

**Availability:** macOS 26.0+, visionOS 2.0+

```swift
var worldTrackingLimitations: Set<WorldTrackingLimitation> { get set }
```

## Discussion

Read this environment value from within a view to obtain the current limitations of the device tracking the user’s surroundings. The device’s capabilities may be limited due to physical circumstances such as the lighting. If any of the limitations occur due to changing circumstances, the set is updated accordingly. For example, the following [`Text`](../text.md) view automatically updates when the world tracking limitations change:

```swift
@Environment(\.worldTrackingLimitations)
private var worldTrackingLimitations

var body: some View {
    Text("Can track translation?" + worldTrackingLimitations
        .contains(.translation) ? "No" : "Yes")
}
```

When the device’s world tracking capabilities are limited, don’t prevent the user from experiencing your app entirely. Instead, try to adapt the user experience to the current circumstances in order to provide a meaningful experience at all times.

## See Also

### Interacting with volumes

- [`onVolumeViewpointChange(updateStrategy:initial:_:)`](../view/onvolumeviewpointchange(updatestrategy_initial___)~b5b17b.md) — Adds an action to perform when the viewpoint of the volume changes.
- [`supportedVolumeViewpoints(_:)`](../view/supportedvolumeviewpoints(__)~d1c368.md) — Specifies which viewpoints are supported for the window bar and ornaments in a volume.
- [`VolumeViewpointUpdateStrategy`](../volumeviewpointupdatestrategy.md) — A type describing when the action provided to [`onVolumeViewpointChange(updateStrategy:initial:_:)`](../view/onvolumeviewpointchange(updatestrategy_initial___)~b5b17b.md) should be called.
- [`Viewpoint3D`](../viewpoint3d.md) — A type describing what direction something is being viewed from.
- [`SquareAzimuth`](../squareazimuth.md) — A type describing what direction something is being viewed from along the horizontal plane and snapped to 4 directions.
- [`WorldAlignmentBehavior`](../worldalignmentbehavior.md) — A type representing the world alignment behavior for a scene.
- [`volumeWorldAlignment(_:)`](../scene/volumeworldalignment(__)~e201e1.md) — Specifies how a volume should be aligned when moved in the world.
- [`WorldScalingBehavior`](../worldscalingbehavior.md) — Specifies the scaling behavior a window should have within the world.
- [`defaultWorldScaling(_:)`](../scene/defaultworldscaling(__)~324c6d.md) — Specify the world scaling behavior for the window.
- [`WorldScalingCompensation`](../worldscalingcompensation.md) — Indicates whether returned metrics will take dynamic scaling into account.
- [`WorldTrackingLimitation`](../worldtrackinglimitation.md) — A structure to represent limitations of tracking the user’s surroundings.
- [`SurfaceSnappingInfo`](../surfacesnappinginfo.md) — A type representing information about the window scenes snap state.
