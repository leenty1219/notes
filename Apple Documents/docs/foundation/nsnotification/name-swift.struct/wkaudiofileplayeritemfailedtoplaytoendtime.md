---
title: "WKAudioFilePlayerItemFailedToPlayToEndTime"
path: /documentation/foundation/nsnotification/name-swift.struct/wkaudiofileplayeritemfailedtoplaytoendtime
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/wkaudiofileplayeritemfailedtoplaytoendtime
kind: property
module: Foundation
platforms: "watchOS 2.0+ (deprecated 6.0)"
---

# WKAudioFilePlayerItemFailedToPlayToEndTime

*Type Property*

A notification that the item failed to play to its end.

**Availability:** watchOS 2.0+ (deprecated 6.0)

```swift
static let WKAudioFilePlayerItemFailedToPlayToEndTime: NSNotification.Name
```

## Discussion

The notification’s object is the player item. There is no `userInfo` dictionary.

## See Also

### WatchKit

- [`WKAccessibilityReduceMotionStatusDidChange`](wkaccessibilityreducemotionstatusdidchange.md) — Tells the interface controller that the reduce motion status has changed.
- [`WKAudioFilePlayerItemDidPlayToEndTime`](wkaudiofileplayeritemdidplaytoendtime.md) — A notification that the item has played successfully to its end. *(deprecated)*
- [`WKAudioFilePlayerItemTimeJumped`](wkaudiofileplayeritemtimejumped.md) — A notification that the item’s current time has changed discontinuously. *(deprecated)*
