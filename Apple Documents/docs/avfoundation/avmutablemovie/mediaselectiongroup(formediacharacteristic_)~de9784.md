---
title: "mediaSelectionGroup(forMediaCharacteristic:)"
path: /documentation/avfoundation/avmutablemovie/mediaselectiongroup(formediacharacteristic:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/mediaselectiongroup(formediacharacteristic:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# mediaSelectionGroup(forMediaCharacteristic:)

*Instance Method*

Returns a media selection group that contains one or more options with the specified media characteristic.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func mediaSelectionGroup(forMediaCharacteristic mediaCharacteristic: AVMediaCharacteristic) -> AVMediaSelectionGroup?
```

## Parameters

- `mediaCharacteristic`: A media characteristic for which to obtain the available media selection options.

  Only [`audible`](../avmediacharacteristic/audible.md), [`visual`](../avmediacharacteristic/visual.md), and [`legible`](../avmediacharacteristic/legible.md) are currently supported.

  - Pass [`audible`](../avmediacharacteristic/audible.md) to return the group of available options for audio media in various languages and for various purposes, such as descriptive audio.
- Pass [`legible`](../avmediacharacteristic/legible.md) to return the group of available options for subtitles in various languages and for various purposes.
- Pass [`visual`](../avmediacharacteristic/visual.md) to return the group of available options for video media.

## Return Value

An [`AVMediaSelectionGroup`](../avmediaselectiongroup.md) that contains one or more options with the specified media characteristic, or `nil` if none could be found.

## Discussion

Use the filtering methods [`AVMediaSelectionGroup`](../avmediaselectiongroup.md) defines to filter the group’s options according to playability, locale, and additional media characteristics.

You can call this method without blocking the current thread after you’ve asynchronously loaded the [`availableMediaCharacteristicsWithMediaSelectionOptions`](../avasset/availablemediacharacteristicswithmediaselectionoptions.md) property.

## See Also

### Accessing media selections

- [`allMediaSelections`](allmediaselections.md) — The array of available media selections for this asset.
- [`availableMediaCharacteristicsWithMediaSelectionOptions`](availablemediacharacteristicswithmediaselectionoptions.md) — An array of media characteristics for which a media selection option is available.
