---
title: "isPlayableOffline"
path: /documentation/avfoundation/avassetcache/isplayableoffline
url: https://developer.apple.com/documentation/avfoundation/avassetcache/isplayableoffline
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 10.0+"
---

# isPlayableOffline

*Instance Property*

A Boolean value that indicates whether the asset is playable without an internet connection.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 10.0+

```swift
var isPlayableOffline: Bool { get }
```

## Discussion

Check the value of this property to determine the asset’s suitability for playback before presenting or attempting to play it.

> **Note**
>
>  A property value of [`true`](../../swift/true.md) doesn’t indicate that all of the asset’s associated media selection options are available for offline playback. Instead, call [`mediaSelectionOptions(in:)`](mediaselectionoptions(in_)~5bf037.md) to determine which media selections are available.

## See Also

### Inspecting the cached media

- [`mediaSelectionOptions(in:)`](mediaselectionoptions(in_)~5bf037.md) — Returns an array of locally cached media selection options that are available for offline use.
- [`mediaPresentationLanguages(for:)`](mediapresentationlanguages(for_)~af5fdc.md) — Returns an array of extended language tags for languages that can be selected for offline operations via use of the AVMediaSelectionGroup’s AVCustomMediaSelectionScheme.
- [`mediaPresentationSettings(for:)`](mediapresentationsettings(for_)~bd22bf.md) — For each AVMediaPresentationSelector defined by the AVCustomMediaSelectionScheme of an AVMediaSelectionGroup, returns the AVMediaPresentationSettings that can be satisfied for offline operations, e.g. playback.
