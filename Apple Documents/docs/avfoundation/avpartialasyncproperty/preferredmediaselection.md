---
title: "preferredMediaSelection"
path: /documentation/avfoundation/avpartialasyncproperty/preferredmediaselection
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/preferredmediaselection
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# preferredMediaSelection

*Type Property*

The default media selections for the media selection groups of an asset.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var preferredMediaSelection: AVAsyncProperty<Root, AVMediaSelection> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading media selections

- [`allMediaSelections`](allmediaselections.md) — The available media selections for an asset.
- [`availableMediaCharacteristicsWithMediaSelectionOptions`](availablemediacharacteristicswithmediaselectionoptions.md) — The media characteristics that provide media selection options.
- [`loadMediaSelectionGroup(for:completionHandler:)`](../avasset/loadmediaselectiongroup(for_completionhandler_)~f0b05c.md) — Loads a media selection group that contains one or more options with the specified media characteristic.
