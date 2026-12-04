---
title: "customMediaSelectionScheme"
path: /documentation/avfoundation/avmediaselectiongroup/custommediaselectionscheme
url: https://developer.apple.com/documentation/avfoundation/avmediaselectiongroup/custommediaselectionscheme
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# customMediaSelectionScheme

*Instance Property*

For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVCustomMediaSelectionScheme provides a collection of custom settings for controlling the presentation of the media.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var customMediaSelectionScheme: AVCustomMediaSelectionScheme? { get }
```

## See Also

### Filtering selection options

- [`playableMediaSelectionOptions(from:)`](playablemediaselectionoptions(from_)~6917fc.md) — Returns an array containing the media selection options from a given array that are playable.
- [`mediaSelectionOptions(from:with:)`](mediaselectionoptions(from_with_)~0446ce.md) — Returns an array containing the media selection options from a given array that match the specified locale.
- [`mediaSelectionOptions(from:withMediaCharacteristics:)`](mediaselectionoptions(from_withmediacharacteristics_)~848e69.md) — Returns an array containing the media selection options from a given array that match given media characteristics.
- [`mediaSelectionOptions(from:withoutMediaCharacteristics:)`](mediaselectionoptions(from_withoutmediacharacteristics_)~ecf2ca.md) — Returns an array containing the media selection options from a given array that do not match given media characteristics.
- [`mediaSelectionOptions(from:filteredAndSortedAccordingToPreferredLanguages:)`](mediaselectionoptions(from_filteredandsortedaccordingtopreferredlanguages_)~00e89e.md) — Returns an array of media selection options, filtering them according to whether their locales match one of the specified languages.
