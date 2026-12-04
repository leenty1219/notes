---
title: "AVPlaybackUserInterfaceMediaSelectionOption"
path: /documentation/avkit/avplaybackuserinterfacemediaselectionoption
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacemediaselectionoption
kind: class
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceMediaSelectionOption

*Class*

Represents a media selection option for audio tracks or subtitle tracks.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
class AVPlaybackUserInterfaceMediaSelectionOption
```

## Overview

This class represents individual media options (such as audio tracks or subtitle tracks) that can be selected by the user in media playback interfaces. Each option provides display information and metadata for user selection.

## Topics

### Initializers

- [`init(coder:)`](avplaybackuserinterfacemediaselectionoption/init(coder_)~4dd5ba.md)
- [`init(displayName:identifier:language:mediaCharacteristics:)`](avplaybackuserinterfacemediaselectionoption/init(displayname_identifier_language_mediacharacteristics_)~c9cf55.md) — Creates a new media selection option.

### Instance Properties

- [`displayName`](avplaybackuserinterfacemediaselectionoption/displayname.md) — Human-readable name for this media option displayed in user interfaces (e.g., “English”, “Spanish (Latin America)”, “Director’s Commentary”).
- [`identifier`](avplaybackuserinterfacemediaselectionoption/identifier.md) — Unique system identifier for this media option, used for programmatic selection and persistence across sessions.
- [`language`](avplaybackuserinterfacemediaselectionoption/language.md) — The language of this media selection option.
- [`mediaCharacteristics`](avplaybackuserinterfacemediaselectionoption/mediacharacteristics.md) — The media characteristics describing accessibility features and content properties of this option. Common values include `AVMediaCharacteristicContainsOnlyForcedSubtitles`, `AVMediaCharacteristicTranscribesSpokenDialogForAccessibility`, ...

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Media selection

- [`AVPlaybackUserInterfaceMediaSelectionControllable`](avplaybackuserinterfacemediaselectioncontrollable-8ee5z.md) — Provides audio and subtitle selection capabilities for media content.
