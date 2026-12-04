---
title: "setupPanelShouldHandleMediaReservations(_:)"
path: /documentation/objectivec/nsobject-swift.class/setuppanelshouldhandlemediareservations(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/setuppanelshouldhandlemediareservations(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# setupPanelShouldHandleMediaReservations(_:)

*Instance Method*

This delegate method allows the delegate to control how media reservations are handled.

**Availability:** macOS

```swift
func setupPanelShouldHandleMediaReservations(_ aPanel: DRSetupPanel!) -> Bool
```

## Parameters

- `aPanel`: The setup panel sending the message.

## Return Value

## Discussion

Return `NO` to indicate the delegate will handle media reservations. Return `YES` to indicate the setupPanel should handle media reservations itself.
