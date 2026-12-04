---
title: "AVMediaSelectionOption"
path: /documentation/avfoundation/avmediaselectionoption
url: https://developer.apple.com/documentation/avfoundation/avmediaselectionoption
kind: class
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVMediaSelectionOption

*Class*

An object that represents a specific option for the presentation of media within a group of options.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVMediaSelectionOption
```

## Mentioned in

- [Selecting subtitles and alternative audio tracks](selecting-subtitles-and-alternative-audio-tracks.md)

## Topics

### Accessing media information

- [`mediaType`](avmediaselectionoption/mediatype.md) — The media type of the media data.
- [`mediaSubTypes`](avmediaselectionoption/mediasubtypes.md) — The media sub-types of the media data associated with the option.
- [`hasMediaCharacteristic(_:)`](avmediaselectionoption/hasmediacharacteristic(__)~a3f21a.md) — Returns a Boolean value that indicates whether the receiver has media with the given media characteristic.

### Managing metadata

- [`commonMetadata`](avmediaselectionoption/commonmetadata.md) — An array of metadata items for each common metadata key for which a value is available.
- [`availableMetadataFormats`](avmediaselectionoption/availablemetadataformats.md) — The metadata formats that contain metadata associated with the option.
- [`metadata(forFormat:)`](avmediaselectionoption/metadata(forformat_)~5ca7e9.md) — Returns an array of metadata items—one for each metadata item in the container of a given format.

### Determining playability

- [`isPlayable`](avmediaselectionoption/isplayable.md) — A Boolean value that indicates whether the media selection option is playable.

### Getting the language and locale settings

- [`displayName`](avmediaselectionoption/displayname.md) — A string suitable for display using the current system locale.
- [`displayName(with:)`](avmediaselectionoption/displayname(with_)~191fce.md) — Returns a string suitable for display using the specified locale.
- [`locale`](avmediaselectionoption/locale.md) — The locale for which the media option was authored.
- [`extendedLanguageTag`](avmediaselectionoption/extendedlanguagetag.md) — The IETF BCP 47 language tag associated with the option

### Getting the associated media selection option

- [`associatedMediaSelectionOption(in:)`](avmediaselectionoption/associatedmediaselectionoption(in_)~602d7e.md) — Returns a media selection option associated with the receiver in a given group.

### Creating a Now Playing language option

- [`makeNowPlayingInfoLanguageOption()`](avmediaselectionoption/makenowplayinginfolanguageoption().md) — Creates a language option for a media selection option.

### Creating a property list representation

- [`propertyList()`](avmediaselectionoption/propertylist().md) — Returns a serializable property list that’s sufficient to identify the option within its group.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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
- [`AVMediaSelectionGroup`](avmediaselectiongroup.md) — An object that represents a collection of mutually exclusive options for the presentation of media within an asset.
- [`AVMutableMediaSelection`](avmutablemediaselection.md) — A mutable object that represents a complete rendition of media selection options on an asset.
- [`AVPlayerMediaSelectionCriteria`](avplayermediaselectioncriteria.md) — An object that specifies the preferred languages and media characteristics for a player.
- [`AVCustomMediaSelectionScheme`](avcustommediaselectionscheme.md) — For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVCustomMediaSelectionScheme provides a collection of custom settings for controlling the presentation...
- [`AVMediaPresentationSelector`](avmediapresentationselector.md) — For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVMediaPresentationSelector represents a collection of mutually exclusive settings.
- [`AVMediaPresentationSetting`](avmediapresentationsetting.md) — For content that has been authored with the express intent of offering an alternative selection interface for AVMediaSelectionOptions, AVMediaPresentationSetting represents a selectable setting for controlling the presentation of the media.
