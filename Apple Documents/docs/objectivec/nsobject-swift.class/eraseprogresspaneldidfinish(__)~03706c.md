---
title: "eraseProgressPanelDidFinish(_:)"
path: /documentation/objectivec/nsobject-swift.class/eraseprogresspaneldidfinish(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/eraseprogresspaneldidfinish(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# eraseProgressPanelDidFinish(_:)

*Instance Method*

Notification sent by the panel after ordering out.

**Availability:** macOS

```swift
func eraseProgressPanelDidFinish(_ aNotification: Notification!)
```

## Parameters

- `aNotification`: Always `DREraseProgressPanelDidFinishNotification` You can retrieve the `DREraseProgressPanel` object in question by sending [`object`](../../foundation/nsnotification/object.md) to `aNotification`.

## Discussion

If the delegate implements this method it will receive the message after the panel is removed from display.
