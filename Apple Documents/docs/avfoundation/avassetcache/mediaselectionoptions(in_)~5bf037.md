---
title: "mediaSelectionOptions(in:)"
path: /documentation/avfoundation/avassetcache/mediaselectionoptions(in:)
url: https://developer.apple.com/documentation/avfoundation/avassetcache/mediaselectionoptions(in:)
kind: method
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 10.0+"
---

# mediaSelectionOptions(in:)

*Instance Method*

Returns an array of locally cached media selection options that are available for offline use.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 10.0+

```swift
func mediaSelectionOptions(in mediaSelectionGroup: AVMediaSelectionGroup) -> [AVMediaSelectionOption]
```

## Parameters

- `mediaSelectionGroup`: The containing media selection group.

## Return Value

The array of media selection options, or an empty array if none are available.

## See Also

### Inspecting the cached media

- [`isPlayableOffline`](isplayableoffline.md) — A Boolean value that indicates whether the asset is playable without an internet connection.
- [`mediaPresentationLanguages(for:)`](mediapresentationlanguages(for_)~af5fdc.md) — Returns an array of extended language tags for languages that can be selected for offline operations via use of the AVMediaSelectionGroup’s AVCustomMediaSelectionScheme.
- [`mediaPresentationSettings(for:)`](mediapresentationsettings(for_)~bd22bf.md) — For each AVMediaPresentationSelector defined by the AVCustomMediaSelectionScheme of an AVMediaSelectionGroup, returns the AVMediaPresentationSettings that can be satisfied for offline operations, e.g. playback.
