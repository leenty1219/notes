---
title: "AVInterfaceTimeControllable"
path: /documentation/avkit/avinterfacetimecontrollable
url: https://developer.apple.com/documentation/avkit/avinterfacetimecontrollable
kind: protocol
module: AVKit
---

# AVInterfaceTimeControllable

*Protocol*

Provides time control and navigation capabilities for media content.

```occ
@protocol AVInterfaceTimeControllable <NSObject>
```

## Topics

### Instance Properties

- [`currentPlaybackPosition`](avinterfacetimecontrollable/currentplaybackposition.md) — The current playback position within the media time, expressed in seconds from the start of the content. This value should be within the bounds defined by the start and duration properties and represents the exact temporal position of pl...
- [`currentSegment`](avinterfacetimecontrollable/currentsegment.md) — The segment containing the current playback position. This property automatically updates as playback progresses through different timeline segments. Use this to determine the current content type (primary vs. secondary) and any special ...
- [`seekableTimeRanges`](avinterfacetimecontrollable/seekabletimeranges.md) — An array of time ranges within the timeline where seeking operations are permitted. Each range is represented as an NSValue wrapping a CMTimeRange structure, defining portions of the timeline where users can jump to specific time positio...
- [`segments`](avinterfacetimecontrollable/segments.md) — Segments representing different content types within the timeline. All segments should be contiguous and collectively cover the entire timeline duration without gaps or overlaps. Each segment defines a specific portion of content (such a...
- [`timeRange`](avinterfacetimecontrollable/timerange.md) — The time range representing the total duration and bounds of the media content. This defines the overall playable timeline, with all segments and seekable ranges falling within this range. Must be key-value observable.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Inherited By

- [`AVInterfaceControllable`](avinterfacecontrollable.md) — A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.
