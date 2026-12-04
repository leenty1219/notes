---
title: "mediaPresentationSettings(for:)"
path: /documentation/avfoundation/avassetcache/mediapresentationsettings(for:)
url: https://developer.apple.com/documentation/avfoundation/avassetcache/mediapresentationsettings(for:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# mediaPresentationSettings(for:)

*Instance Method*

For each AVMediaPresentationSelector defined by the AVCustomMediaSelectionScheme of an AVMediaSelectionGroup, returns the AVMediaPresentationSettings that can be satisfied for offline operations, e.g. playback.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func mediaPresentationSettings(for mediaSelectionGroup: AVMediaSelectionGroup) -> [AVMediaPresentationSelector : [AVMediaPresentationSetting]]
```

## See Also

### Inspecting the cached media

- [`isPlayableOffline`](isplayableoffline.md) — A Boolean value that indicates whether the asset is playable without an internet connection.
- [`mediaSelectionOptions(in:)`](mediaselectionoptions(in_)~5bf037.md) — Returns an array of locally cached media selection options that are available for offline use.
- [`mediaPresentationLanguages(for:)`](mediapresentationlanguages(for_)~af5fdc.md) — Returns an array of extended language tags for languages that can be selected for offline operations via use of the AVMediaSelectionGroup’s AVCustomMediaSelectionScheme.
