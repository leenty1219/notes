---
title: "mediaSelectionOptions(from:withoutMediaCharacteristics:)"
path: /documentation/avfoundation/avmediaselectiongroup/mediaselectionoptions(from:withoutmediacharacteristics:)
url: https://developer.apple.com/documentation/avfoundation/avmediaselectiongroup/mediaselectionoptions(from:withoutmediacharacteristics:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# mediaSelectionOptions(from:withoutMediaCharacteristics:)

*Type Method*

Returns an array containing the media selection options from a given array that do not match given media characteristics.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class func mediaSelectionOptions(from mediaSelectionOptions: [AVMediaSelectionOption], withoutMediaCharacteristics mediaCharacteristics: [AVMediaCharacteristic]) -> [AVMediaSelectionOption]
```

## Parameters

- `mediaSelectionOptions`: An array of [`AVMediaSelectionOption`](../avmediaselectionoption.md) objects to be filtered.
- `mediaCharacteristics`: The media characteristics that must not be present for a media selection option to be present in the output array.

## Return Value

An array containing the media selection options from `array` that lack the media characteristics in `mediaCharacteristics`.

## See Also

### Filtering selection options

- [`playableMediaSelectionOptions(from:)`](playablemediaselectionoptions(from_)~6917fc.md) — Returns an array containing the media selection options from a given array that are playable.
- [`mediaSelectionOptions(from:with:)`](mediaselectionoptions(from_with_)~0446ce.md) — Returns an array containing the media selection options from a given array that match the specified locale.
- [`mediaSelectionOptions(from:withMediaCharacteristics:)`](mediaselectionoptions(from_withmediacharacteristics_)~848e69.md) — Returns an array containing the media selection options from a given array that match given media characteristics.
- [`mediaSelectionOptions(from:filteredAndSortedAccordingToPreferredLanguages:)`](mediaselectionoptions(from_filteredandsortedaccordingtopreferredlanguages_)~00e89e.md) — Returns an array of media selection options, filtering them according to whether their locales match one of the specified languages.
- [`customMediaSelectionScheme`](custommediaselectionscheme.md) — For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVCustomMediaSelectionScheme provides a collection of custom settings for controlling the presentation...
