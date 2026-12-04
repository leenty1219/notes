---
title: "AVPlaybackUserInterfacePlaybackControllable"
path: /documentation/avkit/avplaybackuserinterfaceplaybackcontrollable-81n66
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfaceplaybackcontrollable-81n66
kind: protocol
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfacePlaybackControllable

*Protocol*

Provides playback control and state management for media content.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```occ
@protocol AVPlaybackUserInterfacePlaybackControllable <NSObject>
```

## Topics

### Instance Properties

- [`buffering`](avplaybackuserinterfaceplaybackcontrollable-81n66/buffering.md) — Indicates whether the media source is currently stalled waiting for data. Returns YES when the source cannot immediately sustain continuous playback. This may occur both before `isReady` becomes YES during initial loading, and after `isR...
- [`containsLiveStreamingContent`](avplaybackuserinterfaceplaybackcontrollable-81n66/containslivestreamingcontent.md) — Indicates whether the content is a live stream. Returns YES for live streams and NO for on-demand content. Must be key-value observable.
- [`defaultPlaybackSpeed`](avplaybackuserinterfaceplaybackcontrollable-81n66/defaultplaybackspeed.md) — The default playback speed to use when playback begins. This value is used to set the initial playback rate when starting playback. A value of 1.0 represents normal speed. Must be key-value observable.
- [`error`](avplaybackuserinterfaceplaybackcontrollable-81n66/error.md) — Error information when the source encounters a playback failure. Nil when playback is functioning normally. Must be key-value observable.
- [`playbackSpeed`](avplaybackuserinterfaceplaybackcontrollable-81n66/playbackspeed.md) — The user’s preferred playback speed multiplier. This value is preserved across scanning operations. Must be key-value observable.
- [`playing`](avplaybackuserinterfaceplaybackcontrollable-81n66/playing.md) — Indicates whether playback is active. Setting this property to YES starts playback; setting it to NO pauses it. This property reflects playback intent — it should remain YES while `isBuffering` is YES, indicating that playback should res...
- [`ready`](avplaybackuserinterfaceplaybackcontrollable-81n66/ready.md) — Indicates whether the media source is ready to begin playback. This property should transition from NO to YES once the source has loaded enough data to start playback, and should not revert. Use `isBuffering` to track temporary stalls th...
- [`scanSpeed`](avplaybackuserinterfaceplaybackcontrollable-81n66/scanspeed.md) — The speed multiplier used during scanning (fast-forward or rewind). This is a transient override that is active only while `state` is scanning. It does not affect `playbackSpeed`. When scanning ends, playback resumes at `playbackSpeed`. ...
- [`state`](avplaybackuserinterfaceplaybackcontrollable-81n66/state.md) — The current transport state of the playback source. Must be key-value observable.
- [`supportedSeekCapabilities`](avplaybackuserinterfaceplaybackcontrollable-81n66/supportedseekcapabilities.md) — An option set indicating which timeline navigation operations are supported by this media source. This property defines the available navigation capabilities, including precise seeking to specific time positions and accelerated scanning ...

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Inherited By

- [`AVPlaybackUserInterfaceControllable`](avplaybackuserinterfacecontrollable-7ti30.md) — A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.

## See Also

### Playback control

- [`AVPlaybackUserInterfacePlaybackState`](avplaybackuserinterfaceplaybackstate.md) — Describes possible transport states of the playback source.
- [`AVPlaybackUserInterfaceSeekCapabilities`](avplaybackuserinterfaceseekcapabilities.md) — Describes navigation capabilities of the media source.
