---
title: "setupPanelDeviceSelectionChanged(_:)"
path: /documentation/objectivec/nsobject-swift.class/setuppaneldeviceselectionchanged(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/setuppaneldeviceselectionchanged(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# setupPanelDeviceSelectionChanged(_:)

*Instance Method*

Sent by the default notification center when the device selection in the panel has changed.

**Availability:** macOS

```swift
func setupPanelDeviceSelectionChanged(_ aNotification: Notification!)
```

## Parameters

- `aNotification`: Notification object. This is always `DRSetupPanelDeviceSelectionChangedNotification`.

## Discussion

You can retrieve the `DRSetupPanel` object in question by sending `NSNotification` object to `aNotification`. The userInfo dictionary contains the single key DRSetupPanelSelectedDeviceKey whose value is the `DRDevice` object that is currently selected.
