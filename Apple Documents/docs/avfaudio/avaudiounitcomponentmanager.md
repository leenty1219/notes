---
title: "AVAudioUnitComponentManager"
path: /documentation/avfaudio/avaudiounitcomponentmanager
url: https://developer.apple.com/documentation/avfaudio/avaudiounitcomponentmanager
kind: class
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioUnitComponentManager

*Class*

An object that provides a way to search and query audio components that the system registers.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAudioUnitComponentManager
```

## Overview

The component manager has methods to find various information about the audio components without opening them. Currently, you can only search audio components that are audio units.

The class supports system tags and arbitrary user tags. You can tag each audio unit as part of its definition. Audio unit hosts, such as Logic or GarageBand, can present groupings of audio units according to the tags.

You can search for audio units in the following ways:

- Using a `NSPredicate` instance that contains search strings for tags or descriptions
- Using a block to match on a custom criteria
- Using an `AudioComponentDescription`

## Topics

### Getting the shared manager

- [`shared()`](avaudiounitcomponentmanager/shared().md) — Gets the shared component manager instance.

### Getting matching audio components

- [`components(matching:)`](avaudiounitcomponentmanager/components(matching_)-9qt94~b95991.md) — Gets an array of audio component objects that match the description.
- [`components(matching:)`](avaudiounitcomponentmanager/components(matching_)-96l2c~959f1f.md) — Gets an array of audio component objects that match the search predicate.
- [`components(passingTest:)`](avaudiounitcomponentmanager/components(passingtest_)~3232ad.md) — Gets an array of audio components that pass the block method.

### Getting Audio Unit tags

- [`standardLocalizedTagNames`](avaudiounitcomponentmanager/standardlocalizedtagnames.md) — An array of the localized standard system tags the audio units define.
- [`tagNames`](avaudiounitcomponentmanager/tagnames.md) — An array of all tags the audio unit associates with the current user, and the system tags the audio units define.

### Observing registration changes

- [`AVAudioUnitComponentManager.RegistrationsChangedMessage`](avaudiounitcomponentmanager/registrationschangedmessage.md) — Type-safe notification message for audio unit component registration changes.
- [`registrationsChangedNotification`](avaudiounitcomponentmanager/registrationschangednotification.md) — A notification the component manager generates when it updates its list of components.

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

## See Also

### Component management

- [`AVAudioUnitComponent`](avaudiounitcomponent.md) — An object that provides details about an audio unit.
