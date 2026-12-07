---
title: "cinematicVideoFocusMode"
path: /documentation/avfoundation/avmetadataobject/cinematicvideofocusmode
url: https://developer.apple.com/documentation/avfoundation/avmetadataobject/cinematicvideofocusmode
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# cinematicVideoFocusMode

*Instance Property*

The current focus mode when an object is detected during a Cinematic Video recording.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var cinematicVideoFocusMode: AVCaptureDevice.CinematicVideoFocusMode { get }
```

## Discussion

Default is [`AVCaptureDevice.CinematicVideoFocusMode.none`](../avcapturedevice/cinematicvideofocusmode/none.md).

## See Also

### Inspecting the metadata

- [`bounds`](bounds.md) — The bounding rectangle associated with the metadata.
- [`duration`](duration.md) — The duration of the media associated with this metadata object.
- [`time`](time.md) — The media time value associated with the metadata object.
- [`type`](type.md) — The type of metadata that this object provides.
- [`AVMetadataObject.ObjectType`](objecttype.md) — Constants that identify metadata object types.
- [`isFixedFocus`](isfixedfocus.md) — A BOOL indicating whether this metadata object represents a fixed focus.
- [`groupID`](groupid.md) — An identifier associated with a metadata object used to group it with other metadata objects belonging to a common parent.
- [`objectID`](objectid.md) — A unique identifier for each detected object type (face, body, hands, heads, salient objects and focus-tracked objects) in a collection.
