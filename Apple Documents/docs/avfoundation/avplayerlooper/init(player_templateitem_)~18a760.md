---
title: "init(player:templateItem:)"
path: /documentation/avfoundation/avplayerlooper/init(player:templateitem:)
url: https://developer.apple.com/documentation/avfoundation/avplayerlooper/init(player:templateitem:)
kind: init
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# init(player:templateItem:)

*Initializer*

Creates a player looper that continuously plays the full duration of a player item.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
convenience init(player: AVQueuePlayer, templateItem itemToLoop: AVPlayerItem)
```

## Parameters

- `player`: The queue player to use for playback. The player must not be `nil`.
- `itemToLoop`: The player item to loop, which must not be `nil`.

## Return Value

An new instance of `AVPlayerLooper`.

## Discussion

Creating an instance of this class using this method is equivalent to calling [`init(player:templateItem:timeRange:)`](init(player_templateitem_timerange_)~2d9b11.md) and passing a value of [`invalid`](../../coremedia/cmtimerange/invalid.md) for the `timeRange` parameter.

## See Also

### Creating a player looper

- [`init(player:templateItem:timeRange:existingItemsOrdering:)`](init(player_templateitem_timerange_existingitemsordering_)~5adb2d.md) — Creates a player looper that continuously plays the full duration of a player item while adhering to the specified ordering of existing items in the queue.
- [`init(player:templateItem:timeRange:)`](init(player_templateitem_timerange_)~2d9b11.md) — Creates a player looper that continuously plays the specified time range of a player item.
