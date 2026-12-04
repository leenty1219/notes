---
title: "AVPlaybackUserInterfaceTimeControllable"
path: /documentation/avkit/avplaybackuserinterfacetimecontrollable-50vcy
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacetimecontrollable-50vcy
kind: protocol
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceTimeControllable

*Protocol*

Provides time control and navigation capabilities for media content.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
@MainActor protocol AVPlaybackUserInterfaceTimeControllable : AnyObject, Observable
```

## Topics

### Instance Properties

- [`currentSegment`](avplaybackuserinterfacetimecontrollable-50vcy/currentsegment.md) — The segment containing the current playback position.
- [`playbackPosition`](avplaybackuserinterfacetimecontrollable-50vcy/playbackposition.md) — A snapshot of the current playback position. Must be updated — with a fresh `hostTime` — on play, pause, seek, scan, and buffering state changes. Must be observable.
- [`seekableTimeRanges`](avplaybackuserinterfacetimecontrollable-50vcy/seekabletimeranges.md) — Time ranges within the timeline where seeking operations are permitted.
- [`segments`](avplaybackuserinterfacetimecontrollable-50vcy/segments.md) — Segments representing different content types within the timeline.
- [`timeRange`](avplaybackuserinterfacetimecontrollable-50vcy/timerange.md) — The time range representing the total duration and bounds of the media content.

### Instance Methods

- [`seek(to:tolerance:)`](avplaybackuserinterfacetimecontrollable-50vcy/seek(to_tolerance_)~22f1a2.md) — Requests a seek to the specified position.

## Relationships

### Inherits From

- [`Observable`](../observation/observable.md) — A type that emits notifications to observers when underlying data changes.

### Inherited By

- [`AVPlaybackUserInterfaceControllable`](avplaybackuserinterfacecontrollable-92fri.md) — A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.

## See Also

### Timeline and segments

- [`AVPlaybackUserInterfacePlaybackPosition`](avplaybackuserinterfaceplaybackposition.md) — A snapshot comprising a playback position recorded at a known host time and the rate of position advancement.
- [`AVPlaybackUserInterfaceTimelineSegment`](avplaybackuserinterfacetimelinesegment.md) — Represents a contiguous segment of timeline content with specific playback characteristics.
- [`AVPlaybackUserInterfaceTimelineSegmentType`](avplaybackuserinterfacetimelinesegmenttype.md) — Describes the type of content within a timeline segment.
