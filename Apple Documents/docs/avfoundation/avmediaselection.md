---
title: "AVMediaSelection"
path: /documentation/avfoundation/avmediaselection
url: https://developer.apple.com/documentation/avfoundation/avmediaselection
kind: class
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVMediaSelection

*Class*

An object that represents a complete rendition of media selection options on an asset.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVMediaSelection
```

## Topics

### Inspecting the media selection

- [`selectedMediaOption(in:)`](avmediaselection/selectedmediaoption(in_)~a14c58.md) — Returns the media selection option that’s currently selected in the specified group.
- [`mediaSelectionCriteriaCanBeAppliedAutomatically(to:)`](avmediaselection/mediaselectioncriteriacanbeappliedautomatically(to_)~c6bb4e.md) — Indicates whether the specified media selection group is subject to automatic media selection.

### Accessing the asset

- [`asset`](avmediaselection/asset.md) — The asset associated with the media selection.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVMutableMediaSelection`](avmutablemediaselection.md) — A mutable object that represents a complete rendition of media selection options on an asset.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Media selection

- [Selecting subtitles and alternative audio tracks](selecting-subtitles-and-alternative-audio-tracks.md) — Extend your app’s appeal to users by adding subtitles and alternative audio tracks in their native language.
- [`AVMediaSelectionGroup`](avmediaselectiongroup.md) — An object that represents a collection of mutually exclusive options for the presentation of media within an asset.
- [`AVMediaSelectionOption`](avmediaselectionoption.md) — An object that represents a specific option for the presentation of media within a group of options.
- [`AVMutableMediaSelection`](avmutablemediaselection.md) — A mutable object that represents a complete rendition of media selection options on an asset.
- [`AVPlayerMediaSelectionCriteria`](avplayermediaselectioncriteria.md) — An object that specifies the preferred languages and media characteristics for a player.
- [`AVCustomMediaSelectionScheme`](avcustommediaselectionscheme.md) — For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVCustomMediaSelectionScheme provides a collection of custom settings for controlling the presentation...
- [`AVMediaPresentationSelector`](avmediapresentationselector.md) — For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVMediaPresentationSelector represents a collection of mutually exclusive settings.
- [`AVMediaPresentationSetting`](avmediapresentationsetting.md) — For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVMediaPresentationSetting represents a selectable setting for controlling the presentation of the media.
