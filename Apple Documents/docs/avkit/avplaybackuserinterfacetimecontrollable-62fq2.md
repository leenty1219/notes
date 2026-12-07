---
title: "AVPlaybackUserInterfaceTimeControllable"
path: /documentation/avkit/avplaybackuserinterfacetimecontrollable-62fq2
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacetimecontrollable-62fq2
kind: protocol
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceTimeControllable

*Protocol*

Provides time control and navigation capabilities for media content.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```occ
@protocol AVPlaybackUserInterfaceTimeControllable <NSObject>
```

## Topics

### Instance Properties

- [`currentSegment`](avplaybackuserinterfacetimecontrollable-62fq2/currentsegment.md) — The segment containing the current playback position. This property automatically updates as playback progresses through different timeline segments. Use this to determine the current content type (primary vs. secondary) and any special ...
- [`playbackPosition`](avplaybackuserinterfacetimecontrollable-62fq2/playbackposition.md) — A snapshot of the current playback position. Must be updated — with a fresh `hostTime` — on play, pause, seek, scan, and buffering state changes. Must be key-value observable.
- [`seekableTimeRanges`](avplaybackuserinterfacetimecontrollable-62fq2/seekabletimeranges.md) — An array of time ranges within the timeline where seeking operations are permitted. Each range is represented as an NSValue wrapping a CMTimeRange structure, defining portions of the timeline where users can jump to specific time positio...
- [`segments`](avplaybackuserinterfacetimecontrollable-62fq2/segments.md) — Segments representing different content types within the timeline. All segments should be contiguous and collectively cover the entire timeline duration without gaps or overlaps. Each segment defines a specific portion of content (such a...
- [`timeRange`](avplaybackuserinterfacetimecontrollable-62fq2/timerange.md) — The time range representing the total duration and bounds of the media content. This defines the overall playable timeline, with all segments and seekable ranges falling within this range. For on-demand content, `start` is typically zero...

### Instance Methods

- [`seekToPosition:tolerance:`](avplaybackuserinterfacetimecontrollable-62fq2/seektoposition_tolerance_~5ab532.md) — Requests a seek to the specified position.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Inherited By

- [`AVPlaybackUserInterfaceControllable`](avplaybackuserinterfacecontrollable-7ti30.md) — A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.

## See Also

### Timeline and segments

- [`AVPlaybackUserInterfacePlaybackPosition`](avplaybackuserinterfaceplaybackposition.md) — A snapshot comprising a playback position recorded at a known host time and the rate of position advancement.
- [`AVPlaybackUserInterfaceTimelineSegment`](avplaybackuserinterfacetimelinesegment.md) — Represents a contiguous segment of timeline content with specific playback characteristics.
- [`AVPlaybackUserInterfaceTimelineSegmentType`](avplaybackuserinterfacetimelinesegmenttype.md) — Describes the type of content within a timeline segment.
