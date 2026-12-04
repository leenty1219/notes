---
title: "availableMediaCharacteristicsWithMediaSelectionOptions"
path: /documentation/avfoundation/avcomposition/availablemediacharacteristicswithmediaselectionoptions
url: https://developer.apple.com/documentation/avfoundation/avcomposition/availablemediacharacteristicswithmediaselectionoptions
kind: property
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# availableMediaCharacteristicsWithMediaSelectionOptions

*Instance Property*

An array of media characteristics for which a media selection option is available.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var availableMediaCharacteristicsWithMediaSelectionOptions: [AVMediaCharacteristic] { get }
```

## See Also

### Accessing media selections

- [`allMediaSelections`](allmediaselections.md) — The array of available media selections for this asset.
- [`mediaSelectionGroup(forMediaCharacteristic:)`](mediaselectiongroup(formediacharacteristic_)~de9784.md) — Returns a media selection group that contains one or more options with the specified media characteristic.
