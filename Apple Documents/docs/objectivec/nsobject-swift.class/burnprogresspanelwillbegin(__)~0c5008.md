---
title: "burnProgressPanelWillBegin(_:)"
path: /documentation/objectivec/nsobject-swift.class/burnprogresspanelwillbegin(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/burnprogresspanelwillbegin(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# burnProgressPanelWillBegin(_:)

*Instance Method*

Notification sent by the panel before display.

**Availability:** macOS

```swift
func burnProgressPanelWillBegin(_ aNotification: Notification!)
```

## Parameters

- `aNotification`: 	Always `DRBurnProgressPanelDidFinishNotification`

## Discussion

If the delegate implements this method it will receive the message immediately before the panel is displayed.
