---
title: "MPMoviePlayerThumbnailImageRequestDidFinish"
path: /documentation/foundation/nsnotification/name-swift.struct/mpmovieplayerthumbnailimagerequestdidfinish
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/mpmovieplayerthumbnailimagerequestdidfinish
kind: property
module: Foundation
platforms: "iOS 3.2+ (deprecated 9.0), iPadOS 3.2+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), tvOS 9.0+ (deprecated 9.0)"
---

# MPMoviePlayerThumbnailImageRequestDidFinish

*Type Property*

Posted when a request to capture a thumbnail from a movie has finished whether the request succeeded or failed. Upon successful capture of a thumbnail, the `userInfo` dictionary contains values for the following keys:

**Availability:** iOS 3.2+ (deprecated 9.0), iPadOS 3.2+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), tvOS 9.0+ (deprecated 9.0)

```swift
static let MPMoviePlayerThumbnailImageRequestDidFinish: NSNotification.Name
```

## Discussion

- [`MPMoviePlayerThumbnailImageKey`](../../../mediaplayer/mpmovieplayerthumbnailimagekey.md)
- [`MPMoviePlayerThumbnailTimeKey`](../../../mediaplayer/mpmovieplayerthumbnailtimekey.md)

If the capture request finished with an error, the `userInfo` dictionary contains values for the following two keys:

- [`MPMoviePlayerThumbnailErrorKey`](../../../mediaplayer/mpmovieplayerthumbnailerrorkey.md)
- [`MPMoviePlayerThumbnailTimeKey`](../../../mediaplayer/mpmovieplayerthumbnailtimekey.md)

The movie player whose state has changed is available as the object associated with the notification. The methods to use for capturing movie thumbnails are described in Generating thumbnail images.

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
