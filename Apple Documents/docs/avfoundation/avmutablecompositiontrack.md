---
title: "AVMutableCompositionTrack"
path: /documentation/avfoundation/avmutablecompositiontrack
url: https://developer.apple.com/documentation/avfoundation/avmutablecompositiontrack
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVMutableCompositionTrack

*Class*

A mutable track in a composition that you use to insert, remove, and scale track segments without affecting their low-level representation.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVMutableCompositionTrack
```

## Overview

Use this object to define constraints for the temporal arrangement of the track segments. If you set the composition’s track segments, you can test whether they meet the constraints by calling the [`validateSegments(_:)`](avmutablecompositiontrack/validatesegments(__)~ce597b.md) method.

## Topics

### Configuring track properties

- [`isEnabled`](avmutablecompositiontrack/isenabled.md) — A Boolean value that indicates whether the tracks is in an enabled state.
- [`naturalTimeScale`](avmutablecompositiontrack/naturaltimescale.md) — The time scale in which you can perform time-based operations without extra numerical conversion.
- [`languageCode`](avmutablecompositiontrack/languagecode.md) — The language associated with the track, as an ISO 639-2/T language code.
- [`extendedLanguageTag`](avmutablecompositiontrack/extendedlanguagetag.md) — The language tag associated with the track, as an RFC 4646 language tag.
- [`preferredTransform`](avmutablecompositiontrack/preferredtransform.md) — The preferred transformation of the visual media data for display purposes.
- [`preferredVolume`](avmutablecompositiontrack/preferredvolume.md) — The volume the track prefers for its audible media data.

### Managing time ranges

- [`segments`](avmutablecompositiontrack/segments.md) — The track segments that a composition track contains.
- [`insertEmptyTimeRange(_:)`](avmutablecompositiontrack/insertemptytimerange(__)~337067.md) — Adds or extends an empty time range within the track.
- [`insertTimeRange(_:of:at:)`](avmutablecompositiontrack/inserttimerange(__of_at_)~73f6ab.md) — Inserts a time range of media from a source track into a composition track.
- [`insertTimeRanges(_:of:at:)`](avmutablecompositiontrack/inserttimeranges(__of_at_)~5871f8.md) — Inserts the time ranges of multiple source tracks into a track of a composition.
- [`removeTimeRange(_:)`](avmutablecompositiontrack/removetimerange(__)~99e34c.md) — Removes a time range of media from a composition track.
- [`scaleTimeRange(_:toDuration:)`](avmutablecompositiontrack/scaletimerange(__toduration_)~662e32.md) — Changes the duration of a time range of the track.

### Associating tracks

- [`addTrackAssociation(to:type:)`](avmutablecompositiontrack/addtrackassociation(to_type_)~d10a6d.md) — Establishes a track association of a specific type between two tracks.
- [`removeTrackAssociation(to:type:)`](avmutablecompositiontrack/removetrackassociation(to_type_)~e3d321.md) — Removes an association from a composition track.

### Replacing format descriptions

- [`replaceFormatDescription(_:with:)`](avmutablecompositiontrack/replaceformatdescription(__with_)~007875.md) — Replaces a format description with another or cancels a previous replacement.

### Validating segments

- [`validateSegments(_:)`](avmutablecompositiontrack/validatesegments(__)~ce597b.md) — Returns a Boolean value that indicates whether a given array of track segments conform to the timing rules for a composition track.

## Relationships

### Inherits From

- [`AVCompositionTrack`](avcompositiontrack.md) — A track in a composition that presents media of a uniform type.

### Conforms To

- [`AVAsynchronousKeyValueLoading`](avasynchronouskeyvalueloading.md) — A protocol that defines the interface to load media data asynchronously.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Mutable compositions

- [`AVMutableComposition`](avmutablecomposition.md) — An object that you use to create a new composition from existing assets.
