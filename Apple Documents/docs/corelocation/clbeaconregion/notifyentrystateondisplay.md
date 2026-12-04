---
title: "notifyEntryStateOnDisplay"
path: /documentation/corelocation/clbeaconregion/notifyentrystateondisplay
url: https://developer.apple.com/documentation/corelocation/clbeaconregion/notifyentrystateondisplay
kind: property
module: Core Location
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)"
---

# notifyEntryStateOnDisplay

*Instance Property*

A Boolean value that indicates whether Core Location sends beacon notifications when the device’s display is on.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)

```swift
var notifyEntryStateOnDisplay: Bool { get set }
```

## Discussion

When you set this to [`true`](../../swift/true.md), the location manager sends beacon notifications when the user turns on the display and the device is already inside the region. These are notifications the framework sends even if your app isn’t running. In that situation, the system launches your app into the background so that it can handle the notifications. In both situations, the location manager calls the [`locationManager(_:didDetermineState:for:)`](../cllocationmanagerdelegate/locationmanager(__diddeterminestate_for_)~07b5f2.md) method of its delegate object.

The default value for this property is [`false`](../../swift/false.md).
