---
title: "mediaPresentationLanguages(for:)"
path: /documentation/avfoundation/avassetcache/mediapresentationlanguages(for:)
url: https://developer.apple.com/documentation/avfoundation/avassetcache/mediapresentationlanguages(for:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# mediaPresentationLanguages(for:)

*Instance Method*

Returns an array of extended language tags for languages that can be selected for offline operations via use of the AVMediaSelectionGroup’s AVCustomMediaSelectionScheme.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func mediaPresentationLanguages(for mediaSelectionGroup: AVMediaSelectionGroup) -> [String]
```

## See Also

### Inspecting the cached media

- [`isPlayableOffline`](isplayableoffline.md) — A Boolean value that indicates whether the asset is playable without an internet connection.
- [`mediaSelectionOptions(in:)`](mediaselectionoptions(in_)~5bf037.md) — Returns an array of locally cached media selection options that are available for offline use.
- [`mediaPresentationSettings(for:)`](mediapresentationsettings(for_)~bd22bf.md) — For each AVMediaPresentationSelector defined by the AVCustomMediaSelectionScheme of an AVMediaSelectionGroup, returns the AVMediaPresentationSettings that can be satisfied for offline operations, e.g. playback.
