---
title: "MPMoviePlayerWillEnterFullscreen"
path: /documentation/foundation/nsnotification/name-swift.struct/mpmovieplayerwillenterfullscreen
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/mpmovieplayerwillenterfullscreen
kind: property
module: Foundation
platforms: "iOS 3.2+ (deprecated 9.0), iPadOS 3.2+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), tvOS 9.0+ (deprecated 9.0)"
---

# MPMoviePlayerWillEnterFullscreen

*Type Property*

Posted when a movie player is about to enter full-screen mode.

**Availability:** iOS 3.2+ (deprecated 9.0), iPadOS 3.2+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), tvOS 9.0+ (deprecated 9.0)

```swift
static let MPMoviePlayerWillEnterFullscreen: NSNotification.Name
```

## Discussion

The `userInfo` dictionary contains keys whose values describe the transition animation used to enter full-screen mode. See [Fullscreen notification keys](../../../mediaplayer/fullscreen-notification-keys.md).

A movie player can enter full screen mode programmatically (see the [`setFullscreen(_:animated:)`](../../../mediaplayer/mpmovieplayercontroller/setfullscreen(__animated_)~db7cf2.md) method) or by user interaction. The movie player whose state has changed is available as the object associated with the notification.

## See Also

### MediaPlayer

- [`MPMusicPlayerControllerQueueDidChange`](mpmusicplayercontrollerqueuedidchange.md) — Indicates the music player’s queue changed.
- [`MPMediaLibraryDidChange`](mpmedialibrarydidchange.md) — Indicates the media library has changed.
- [`MPMediaPlaybackIsPreparedToPlayDidChange`](mpmediaplaybackispreparedtoplaydidchange.md) — Indicates that the prepared to play status of the media player has changed. *(deprecated)*
- [`MPMusicPlayerControllerNowPlayingItemDidChange`](mpmusicplayercontrollernowplayingitemdidchange.md) — Posted when the currently playing media item has changed.
- [`MPMusicPlayerControllerPlaybackStateDidChange`](mpmusicplayercontrollerplaybackstatedidchange.md) — Posted when the playback state changes programmatically or by user action.
- [`MPMusicPlayerControllerVolumeDidChange`](mpmusicplayercontrollervolumedidchange.md) — Posted when the audio playback volume for the music player has changed.
- [`MPMovieDurationAvailable`](mpmoviedurationavailable.md) — Posted when the duration of a movie has been determined. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMovieMediaTypesAvailable`](mpmoviemediatypesavailable.md) — Posted when the available media types in a movie are determined. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMovieNaturalSizeAvailable`](mpmovienaturalsizeavailable.md) — Posted when the natural frame size of a movie is first determined or subsequently changes. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMoviePlayerDidEnterFullscreen`](mpmovieplayerdidenterfullscreen.md) — Posted when a movie player has entered full-screen mode. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMoviePlayerDidExitFullscreen`](mpmovieplayerdidexitfullscreen.md) — Posted when a movie player has exited full-screen mode. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMoviePlayerIsAirPlayVideoActiveDidChange`](mpmovieplayerisairplayvideoactivedidchange.md) — Posted when a movie player has started or ended playing a movie via AirPlay. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMoviePlayerLoadStateDidChange`](mpmovieplayerloadstatedidchange.md) — Posted when a movie player’s network buffering state has changed. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMoviePlayerNowPlayingMovieDidChange`](mpmovieplayernowplayingmoviedidchange.md) — Posted when the currently playing movie has changed. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMoviePlayerPlaybackDidFinish`](mpmovieplayerplaybackdidfinish.md) — Posted when a movie has finished playing. *(deprecated)*
