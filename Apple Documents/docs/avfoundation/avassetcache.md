---
title: "AVAssetCache"
path: /documentation/avfoundation/avassetcache
url: https://developer.apple.com/documentation/avfoundation/avassetcache
kind: class
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 10.0+"
---

# AVAssetCache

*Class*

An object that you use to inspect locally cached media data.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 10.0+

```swift
class AVAssetCache
```

## Overview

You can download HTTP Live Streaming assets to an iOS device using the [`AVAssetDownloadURLSession`](avassetdownloadurlsession.md) and [`AVAssetDownloadTask`](avassetdownloadtask.md) classes.

## Topics

### Inspecting the cached media

- [`isPlayableOffline`](avassetcache/isplayableoffline.md) — A Boolean value that indicates whether the asset is playable without an internet connection.
- [`mediaSelectionOptions(in:)`](avassetcache/mediaselectionoptions(in_)~5bf037.md) — Returns an array of locally cached media selection options that are available for offline use.
- [`mediaPresentationLanguages(for:)`](avassetcache/mediapresentationlanguages(for_)~af5fdc.md) — Returns an array of extended language tags for languages that can be selected for offline operations via use of the AVMediaSelectionGroup’s AVCustomMediaSelectionScheme.
- [`mediaPresentationSettings(for:)`](avassetcache/mediapresentationsettings(for_)~bd22bf.md) — For each AVMediaPresentationSelector defined by the AVCustomMediaSelectionScheme of an AVMediaSelectionGroup, returns the AVMediaPresentationSettings that can be satisfied for offline operations, e.g. playback.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
