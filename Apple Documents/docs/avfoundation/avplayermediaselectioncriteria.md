---
title: "AVPlayerMediaSelectionCriteria"
path: /documentation/avfoundation/avplayermediaselectioncriteria
url: https://developer.apple.com/documentation/avfoundation/avplayermediaselectioncriteria
kind: class
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVPlayerMediaSelectionCriteria

*Class*

An object that specifies the preferred languages and media characteristics for a player.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVPlayerMediaSelectionCriteria
```

## Overview

An instance of this object represents the languages and media characteristics of assets that contain media selection options that a player attempts to select automatically when preparing and playing items. It lists the languages and media characteristics in their preferred order.

## Topics

### Creating media selection criteria

- [`init(preferredLanguages:preferredMediaCharacteristics:)`](avplayermediaselectioncriteria/init(preferredlanguages_preferredmediacharacteristics_)~80e4f9.md) — Creates media selection criteria with the preferred languages and media characteristics.
- [`init(principalMediaCharacteristics:preferredLanguages:preferredMediaCharacteristics:)`](avplayermediaselectioncriteria/init(principalmediacharacteristics_preferredlanguages_preferredmediacharacteristics_)~118957.md) — Creates media selection criteria with the principal media characteristics, and preferred languages and media characteristics.

### Retrieving selection criteria settings

- [`preferredLanguages`](avplayermediaselectioncriteria/preferredlanguages.md) — An array of language identifiers in preferred order.
- [`preferredMediaCharacteristics`](avplayermediaselectioncriteria/preferredmediacharacteristics.md) — An array of media characteristics in preferred order.
- [`principalMediaCharacteristics`](avplayermediaselectioncriteria/principalmediacharacteristics.md) — An array of media characteristics that are essential to select when choosing media with a particular characteristic.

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

## See Also

### Media selection

- [Selecting subtitles and alternative audio tracks](selecting-subtitles-and-alternative-audio-tracks.md) — Extend your app’s appeal to users by adding subtitles and alternative audio tracks in their native language.
- [`AVMediaSelection`](avmediaselection.md) — An object that represents a complete rendition of media selection options on an asset.
- [`AVMediaSelectionGroup`](avmediaselectiongroup.md) — An object that represents a collection of mutually exclusive options for the presentation of media within an asset.
- [`AVMediaSelectionOption`](avmediaselectionoption.md) — An object that represents a specific option for the presentation of media within a group of options.
- [`AVMutableMediaSelection`](avmutablemediaselection.md) — A mutable object that represents a complete rendition of media selection options on an asset.
- [`AVCustomMediaSelectionScheme`](avcustommediaselectionscheme.md) — For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVCustomMediaSelectionScheme provides a collection of custom settings for controlling the presentation...
- [`AVMediaPresentationSelector`](avmediapresentationselector.md) — For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVMediaPresentationSelector represents a collection of mutually exclusive settings.
- [`AVMediaPresentationSetting`](avmediapresentationsetting.md) — For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVMediaPresentationSetting represents a selectable setting for controlling the presentation of the media.
