---
title: "eraseProgressPanelWillBegin(_:)"
path: /documentation/objectivec/nsobject-swift.class/eraseprogresspanelwillbegin(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/eraseprogresspanelwillbegin(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# eraseProgressPanelWillBegin(_:)

*Instance Method*

Notification sent by the panel before display.

**Availability:** macOS

```swift
func eraseProgressPanelWillBegin(_ aNotification: Notification!)
```

## Parameters

- `aNotification`: Always `DREraseProgressPanelWillBeginNotification` You can retrieve the `DREraseProgressPanel` object in question by sending [`object`](../../foundation/nsnotification/object.md) to `aNotification`.

## Discussion

If the delegate implements this method it will receive the message immediately before the panel is displayed.
