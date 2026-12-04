---
title: "AVMediaSelectionGroup"
path: /documentation/avfoundation/avmediaselectiongroup
url: https://developer.apple.com/documentation/avfoundation/avmediaselectiongroup
kind: class
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVMediaSelectionGroup

*Class*

An object that represents a collection of mutually exclusive options for the presentation of media within an asset.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVMediaSelectionGroup
```

## Mentioned in

- [Selecting subtitles and alternative audio tracks](selecting-subtitles-and-alternative-audio-tracks.md)

## Topics

### Accessing media selection options

- [`options`](avmediaselectiongroup/options.md) — A collection of mutually exclusive media selection options
- [`mediaSelectionOption(withPropertyList:)`](avmediaselectiongroup/mediaselectionoption(withpropertylist_)~dc5d5c.md) — Returns the media selection options that match the given property list.
- [`defaultOption`](avmediaselectiongroup/defaultoption.md) — The default option in the group.

### Configuring empty selection behavior

- [`allowsEmptySelection`](avmediaselectiongroup/allowsemptyselection.md) — A Boolean value that indicates whether it’s possible to present none of the options in the group when an associated player item is played.

### Filtering selection options

- [`playableMediaSelectionOptions(from:)`](avmediaselectiongroup/playablemediaselectionoptions(from_)~6917fc.md) — Returns an array containing the media selection options from a given array that are playable.
- [`mediaSelectionOptions(from:with:)`](avmediaselectiongroup/mediaselectionoptions(from_with_)~0446ce.md) — Returns an array containing the media selection options from a given array that match the specified locale.
- [`mediaSelectionOptions(from:withMediaCharacteristics:)`](avmediaselectiongroup/mediaselectionoptions(from_withmediacharacteristics_)~848e69.md) — Returns an array containing the media selection options from a given array that match given media characteristics.
- [`mediaSelectionOptions(from:withoutMediaCharacteristics:)`](avmediaselectiongroup/mediaselectionoptions(from_withoutmediacharacteristics_)~ecf2ca.md) — Returns an array containing the media selection options from a given array that do not match given media characteristics.
- [`mediaSelectionOptions(from:filteredAndSortedAccordingToPreferredLanguages:)`](avmediaselectiongroup/mediaselectionoptions(from_filteredandsortedaccordingtopreferredlanguages_)~00e89e.md) — Returns an array of media selection options, filtering them according to whether their locales match one of the specified languages.
- [`customMediaSelectionScheme`](avmediaselectiongroup/custommediaselectionscheme.md) — For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVCustomMediaSelectionScheme provides a collection of custom settings for controlling the presentation...

### Creating a Now Playing language option group

- [`makeNowPlayingInfoLanguageOptionGroup()`](avmediaselectiongroup/makenowplayinginfolanguageoptiongroup().md) — Creates a language option group from the media selection group.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVAssetWriterInputGroup`](avassetwriterinputgroup.md) — A group of inputs with tracks that are mutually exclusive to each other for playback or processing.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Media selection

- [Selecting subtitles and alternative audio tracks](selecting-subtitles-and-alternative-audio-tracks.md) — Extend your app’s appeal to users by adding subtitles and alternative audio tracks in their native language.
- [`AVMediaSelection`](avmediaselection.md) — An object that represents a complete rendition of media selection options on an asset.
- [`AVMediaSelectionOption`](avmediaselectionoption.md) — An object that represents a specific option for the presentation of media within a group of options.
- [`AVMutableMediaSelection`](avmutablemediaselection.md) — A mutable object that represents a complete rendition of media selection options on an asset.
- [`AVPlayerMediaSelectionCriteria`](avplayermediaselectioncriteria.md) — An object that specifies the preferred languages and media characteristics for a player.
- [`AVCustomMediaSelectionScheme`](avcustommediaselectionscheme.md) — For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVCustomMediaSelectionScheme provides a collection of custom settings for controlling the presentation...
- [`AVMediaPresentationSelector`](avmediapresentationselector.md) — For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVMediaPresentationSelector represents a collection of mutually exclusive settings.
- [`AVMediaPresentationSetting`](avmediapresentationsetting.md) — For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVMediaPresentationSetting represents a selectable setting for controlling the presentation of the media.
