---
title: "MPMusicPlayerControllerVolumeDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/mpmusicplayercontrollervolumedidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/mpmusicplayercontrollervolumedidchange
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# MPMusicPlayerControllerVolumeDidChange

*Type Property*

Posted when the audio playback volume for the music player has changed.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
static let MPMusicPlayerControllerVolumeDidChange: NSNotification.Name
```

## Discussion

The object associated with the notification is the music player whose playback volume changed. The notification has no `userInfo` dictionary.

## See Also

### MediaPlayer

- [`MPMusicPlayerControllerQueueDidChange`](mpmusicplayercontrollerqueuedidchange.md) — Indicates the music player’s queue changed.
- [`MPMediaLibraryDidChange`](mpmedialibrarydidchange.md) — Indicates the media library has changed.
- [`MPMediaPlaybackIsPreparedToPlayDidChange`](mpmediaplaybackispreparedtoplaydidchange.md) — Indicates that the prepared to play status of the media player has changed. *(deprecated)*
- [`MPMusicPlayerControllerNowPlayingItemDidChange`](mpmusicplayercontrollernowplayingitemdidchange.md) — Posted when the currently playing media item has changed.
- [`MPMusicPlayerControllerPlaybackStateDidChange`](mpmusicplayercontrollerplaybackstatedidchange.md) — Posted when the playback state changes programmatically or by user action.
- [`MPMovieDurationAvailable`](mpmoviedurationavailable.md) — Posted when the duration of a movie has been determined. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMovieMediaTypesAvailable`](mpmoviemediatypesavailable.md) — Posted when the available media types in a movie are determined. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMovieNaturalSizeAvailable`](mpmovienaturalsizeavailable.md) — Posted when the natural frame size of a movie is first determined or subsequently changes. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMoviePlayerDidEnterFullscreen`](mpmovieplayerdidenterfullscreen.md) — Posted when a movie player has entered full-screen mode. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMoviePlayerDidExitFullscreen`](mpmovieplayerdidexitfullscreen.md) — Posted when a movie player has exited full-screen mode. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMoviePlayerIsAirPlayVideoActiveDidChange`](mpmovieplayerisairplayvideoactivedidchange.md) — Posted when a movie player has started or ended playing a movie via AirPlay. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMoviePlayerLoadStateDidChange`](mpmovieplayerloadstatedidchange.md) — Posted when a movie player’s network buffering state has changed. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMoviePlayerNowPlayingMovieDidChange`](mpmovieplayernowplayingmoviedidchange.md) — Posted when the currently playing movie has changed. There is no `userInfo` dictionary. *(deprecated)*
- [`MPMoviePlayerPlaybackDidFinish`](mpmovieplayerplaybackdidfinish.md) — Posted when a movie has finished playing. *(deprecated)*
- [`MPMoviePlayerPlaybackStateDidChange`](mpmovieplayerplaybackstatedidchange.md) — Posted when a movie player’s playback state has changed. There is no `userInfo` dictionary. *(deprecated)*
