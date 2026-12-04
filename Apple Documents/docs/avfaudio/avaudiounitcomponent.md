---
title: "AVAudioUnitComponent"
path: /documentation/avfaudio/avaudiounitcomponent
url: https://developer.apple.com/documentation/avfaudio/avaudiounitcomponent
kind: class
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioUnitComponent

*Class*

An object that provides details about an audio unit.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAudioUnitComponent
```

## Overview

Details can include information such as type, subtype, manufacturer, and location. An `AVAudioUnitComponent` can include user tags, which you can query later for display.

## Topics

### Getting the audio component

- [`audioComponent`](avaudiounitcomponent/audiocomponent.md) — The underlying audio component.

### Getting Audio Unit component information

- [`audioComponentDescription`](avaudiounitcomponent/audiocomponentdescription.md) — The audio component description.
- [`availableArchitectures`](avaudiounitcomponent/availablearchitectures.md) — An array of architectures that the audio unit supports.
- [`configurationDictionary`](avaudiounitcomponent/configurationdictionary.md) — The audio unit component’s configuration dictionary.
- [`hasCustomView`](avaudiounitcomponent/hascustomview.md) — A Boolean value that indicates whether the audio unit component has a custom view.
- [`hasMIDIInput`](avaudiounitcomponent/hasmidiinput.md) — A Boolean value that indicates whether the audio unit component has MIDI input.
- [`hasMIDIOutput`](avaudiounitcomponent/hasmidioutput.md) — A Boolean value that indicates whether the audio unit component has MIDI output.
- [`manufacturerName`](avaudiounitcomponent/manufacturername.md) — The name of the manufacturer of the audio unit component.
- [`name`](avaudiounitcomponent/name.md) — The name of the audio unit component.
- [`passesAUVal`](avaudiounitcomponent/passesauval.md) — A Boolean value that indicates whether the audio unit component passes the validation tests.
- [`isSandboxSafe`](avaudiounitcomponent/issandboxsafe.md) — A Boolean value that indicates whether the audio unit component is safe for sandboxing.
- [`supportsNumberInputChannels(_:outputChannels:)`](avaudiounitcomponent/supportsnumberinputchannels(__outputchannels_)~c4ed24.md) — Gets a Boolean value that indicates whether the audio unit component supports the specified number of input and output channels.
- [`typeName`](avaudiounitcomponent/typename.md) — The audio unit component type.
- [`version`](avaudiounitcomponent/version.md) — The audio unit component version number.
- [`versionString`](avaudiounitcomponent/versionstring.md) — A string that represents the audio unit component version number.
- [`componentURL`](avaudiounitcomponent/componenturl.md) — The URL of the audio unit component. *(deprecated)*

### Getting Audio Unit component tags

- [`iconURL`](avaudiounitcomponent/iconurl.md) — The URL of an icon that represents the audio unit component.
- [`icon`](avaudiounitcomponent/icon.md) — An icon that represents the component.
- [`localizedTypeName`](avaudiounitcomponent/localizedtypename.md) — The localized type name of the component.
- [`allTagNames`](avaudiounitcomponent/alltagnames.md) — An array of tag names for the audio unit component.
- [`userTagNames`](avaudiounitcomponent/usertagnames.md) — An array of tags the user creates.
- [`AVAudioUnitComponent.TagsDidChangeMessage`](avaudiounitcomponent/tagsdidchangemessage.md) — Type-safe notification message for audio unit component tag changes.

### Identifying manufacturers

- [`AVAudioUnitManufacturerNameApple`](avaudiounitmanufacturernameapple.md) — The audio unit manufacturer is Apple.

### Identifying component types

- [`AVAudioUnitTypeOutput`](avaudiounittypeoutput.md) — An audio unit type that represents an output.
- [`AVAudioUnitTypeMusicDevice`](avaudiounittypemusicdevice.md) — An audio unit type that represents a music device.
- [`AVAudioUnitTypeMusicEffect`](avaudiounittypemusiceffect.md) — An audio unit type that represents a music effect.
- [`AVAudioUnitTypeFormatConverter`](avaudiounittypeformatconverter.md) — An audio unit type that represents a format converter.
- [`AVAudioUnitTypeEffect`](avaudiounittypeeffect.md) — An audio unit type that represents an effect.
- [`AVAudioUnitTypeMixer`](avaudiounittypemixer.md) — An audio unit type that represents a mixer.
- [`AVAudioUnitTypePanner`](avaudiounittypepanner.md) — An audio unit type that represents a panner.
- [`AVAudioUnitTypeGenerator`](avaudiounittypegenerator.md) — An audio unit type that represents a generator.
- [`AVAudioUnitTypeOfflineEffect`](avaudiounittypeofflineeffect.md) — An audio unit type that represents an offline effect.
- [`AVAudioUnitTypeMIDIProcessor`](avaudiounittypemidiprocessor.md) — An audio unit type that represents a MIDI processor.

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

- [`AVAudioUnitComponentManager`](avaudiounitcomponentmanager.md) — An object that provides a way to search and query audio components that the system registers.
