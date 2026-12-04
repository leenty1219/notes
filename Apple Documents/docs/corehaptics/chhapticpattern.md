---
title: "CHHapticPattern"
path: /documentation/corehaptics/chhapticpattern
url: https://developer.apple.com/documentation/corehaptics/chhapticpattern
kind: class
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticPattern

*Class*

An object representing a haptic waveform.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
class CHHapticPattern
```

## Mentioned in

- [Playing a single-tap haptic pattern](playing-a-single-tap-haptic-pattern.md)

## Overview

A haptic pattern represents the waveform of a haptic through a hierarchical set of key-value pairs, starting at the topmost level with a [`CHHapticPattern.Key`](chhapticpattern/key.md). This key marks the beginning of an array of events and [`parameterID`](chhapticpattern/key/parameterid.md) definitions. Each event has an associated time that indicates when the system delivers the event to the haptic engine.

![A diagram showing the contents of a pattern: its keys, values, and subdictionaries.](https://developer.apple.com/images/com.apple.corehaptics/media-3163328@2x.png)

These key-value pairs represent not only events constituting the pattern, but also individual parameters of each event, which are characteristics of the haptic, such as sharpness and intensity. More complicated patterns also contain key-value pairs for parameter curves, which you can use to modulate parameters over time.

### Haptic Patterns

To add haptics to your app, you create an instance of [`CHHapticEngine`](chhapticengine.md), load a pattern, and use the engine to create a player to play that pattern. You create a pattern in one of three ways:

- **Dictionaries**. Each entry in the dictionary defines a single characteristic of the haptic, like its intensity, start time, or duration. See [Playing a single-tap haptic pattern](playing-a-single-tap-haptic-pattern.md) to learn more about creating a dictionary inline.
- **Arrays of events and parameters**. The [`CHHapticEvent`](chhapticevent.md) class represents a haptic event as an object in code. The key-value pairs in a dictionary correspond to the properties and parameters associated with a [`CHHapticEvent`](chhapticevent.md). Haptic event objects are just another representation of the haptics dictionary.
- **AHAP files**. This JSON-compliant file format specifies a haptic pattern through key-value pairs, analogous to a dictionary literal, except in a text file. Add this file to your Xcode project bundle.

You can produce the same kind of content with all forms of pattern creation.

### Haptic Intensity and Sharpness

Regardless of the building block you choose to generate a custom haptic, you can control its intensity and sharpness. Intensity varies the haptic’s amplitude or strength. Sharpness lets you determine the character of the haptic experience. For example, you can use sharpness values to convey an experience that’s crisp, precise, and mechanical, or one that’s soft, rounded, and organic.

## Topics

### Creating a Haptic Pattern

- [`init(contentsOf:)`](chhapticpattern/init(contentsof_)~d53f41.md) — Creates a haptic pattern with the contents of an AHAP file.
- [`init(events:parameterCurves:)`](chhapticpattern/init(events_parametercurves_)~5e5001.md) — Constructs a haptic pattern from a series of events and parameter curves.
- [`init(events:parameters:)`](chhapticpattern/init(events_parameters_)~89a774.md) — Constructs a haptic pattern from a series of events and parameters.
- [`init(dictionary:)`](chhapticpattern/init(dictionary_)~7b3592.md) — Creates a haptic pattern from a property list dictionary.
- [`CHHapticPattern.Key`](chhapticpattern/key.md) — Constants that define the keys you use to create a haptic pattern dictionary.

### Retrieving Haptic Pattern Duration

- [`duration`](chhapticpattern/duration.md) — The duration of the haptic pattern, in seconds.

### Exporting a Haptic Pattern

- [`exportDictionary()`](chhapticpattern/exportdictionary().md) — Returns the dictionary representation of the haptic pattern.

### Initializers

- [`init(contentsOfURL:)`](chhapticpattern/init(contentsofurl_)~9663fe.md)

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

### Essentials

- [Preparing your app to play haptics](preparing-your-app-to-play-haptics.md) — Set up your app to play haptics.
- [Playing a single-tap haptic pattern](playing-a-single-tap-haptic-pattern.md) — Create and play a transient haptic pattern from a dictionary literal inline.
- [`CHHapticEngine`](chhapticengine.md) — An object that represents the connection to the haptic server.
- [`CHHapticPatternPlayer`](chhapticpatternplayer.md) — A protocol that defines a standard pattern player capable of playing haptic patterns with fixed parameters.
- [`CHHapticAdvancedPatternPlayer`](chhapticadvancedpatternplayer.md) — A protocol that defines an advanced pattern player capable of looping, seeking, pausing, and resuming haptic playback.
