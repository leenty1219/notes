---
title: "WKAccessibilityReduceMotionStatusDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/wkaccessibilityreducemotionstatusdidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/wkaccessibilityreducemotionstatusdidchange
kind: property
module: Foundation
platforms: "watchOS 4.0+"
---

# WKAccessibilityReduceMotionStatusDidChange

*Type Property*

Tells the interface controller that the reduce motion status has changed.

**Availability:** watchOS 4.0+

```swift
static let WKAccessibilityReduceMotionStatusDidChange: NSNotification.Name
```

## Discussion

Use this notification to customize your application’s user interface for when reduced motion is enabled. You can also use the [`WKAccessibilityIsReduceMotionEnabled()`](../../../watchkit/wkaccessibilityisreducemotionenabled().md) function to determine whether reduced motion is enabled.

Observe this notification using the default notification center. This notification doesn’t include a parameter.

## See Also

### WatchKit

- [`WKAudioFilePlayerItemDidPlayToEndTime`](wkaudiofileplayeritemdidplaytoendtime.md) — A notification that the item has played successfully to its end. *(deprecated)*
- [`WKAudioFilePlayerItemFailedToPlayToEndTime`](wkaudiofileplayeritemfailedtoplaytoendtime.md) — A notification that the item failed to play to its end. *(deprecated)*
- [`WKAudioFilePlayerItemTimeJumped`](wkaudiofileplayeritemtimejumped.md) — A notification that the item’s current time has changed discontinuously. *(deprecated)*
