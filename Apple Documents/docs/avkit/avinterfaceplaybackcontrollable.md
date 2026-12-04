---
title: "AVInterfacePlaybackControllable"
path: /documentation/avkit/avinterfaceplaybackcontrollable
url: https://developer.apple.com/documentation/avkit/avinterfaceplaybackcontrollable
kind: protocol
module: AVKit
---

# AVInterfacePlaybackControllable

*Protocol*

Provides playback control and state management for media content.

```occ
@protocol AVInterfacePlaybackControllable <NSObject>
```

## Topics

### Instance Properties

- [`buffering`](avinterfaceplaybackcontrollable/buffering.md) — Indicates whether the media source is currently buffering content. Returns YES when the source is loading data and cannot immediately continue playback. Must be key-value observable.
- [`containsLiveStreamingContent`](avinterfaceplaybackcontrollable/containslivestreamingcontent.md) — Indicates whether the content contains live streaming content. Returns YES for live streams and NO for on-demand content. Must be key-value observable.
- [`defaultPlaybackSpeed`](avinterfaceplaybackcontrollable/defaultplaybackspeed.md) — The default playback speed to use when playback begins. This value is used to set the initial playback rate when starting playback. A value of 1.0 represents normal speed. Must be key-value observable.
- [`playbackError`](avinterfaceplaybackcontrollable/playbackerror.md) — Error information when the source encounters a playback failure. Nil when playback is functioning normally. Must be key-value observable.
- [`playbackSpeed`](avinterfaceplaybackcontrollable/playbackspeed.md) — The current playback speed multiplier. A value of 1.0 represents normal speed, values greater than 1.0 represent faster playback, and values between 0.0 and 1.0 represent slower playback. Must be key-value observable.
- [`playing`](avinterfaceplaybackcontrollable/playing.md) — Indicates whether the media is currently playing. Setting this property starts or pauses playback. Must be key-value observable.
- [`ready`](avinterfaceplaybackcontrollable/ready.md) — Indicates whether the media source is ready for playback operations. Returns YES when the source has sufficient data and is prepared to begin playback. Use this property to determine when playback controls should be enabled and when the ...
- [`scanSpeed`](avinterfaceplaybackcontrollable/scanspeed.md) — The scanning speed multiplier used during fast-forward or rewind operations. A positive value indicates forward scanning, negative indicates backward scanning. Must be key-value observable.
- [`state`](avinterfaceplaybackcontrollable/state.md) — The current operational state of the interface source. Must be key-value observable.
- [`supportedSeekCapabilities`](avinterfaceplaybackcontrollable/supportedseekcapabilities.md) — An option set indicating which timeline navigation operations are supported by this media source. This property defines the available navigation capabilities, including precise seeking to specific time positions and accelerated scanning ...

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Inherited By

- [`AVInterfaceControllable`](avinterfacecontrollable.md) — A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.
