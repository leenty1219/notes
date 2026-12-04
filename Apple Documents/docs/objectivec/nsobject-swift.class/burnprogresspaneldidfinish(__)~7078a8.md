---
title: "burnProgressPanelDidFinish(_:)"
path: /documentation/objectivec/nsobject-swift.class/burnprogresspaneldidfinish(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/burnprogresspaneldidfinish(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# burnProgressPanelDidFinish(_:)

*Instance Method*

Notification sent by the panel after ordering out.

**Availability:** macOS

```swift
func burnProgressPanelDidFinish(_ aNotification: Notification!)
```

## Parameters

- `aNotification`: 	Always `DRBurnProgressPanelDidFinishNotification`

## Discussion

If the delegate implements this method it will receive the message after the panel is removed from display.
