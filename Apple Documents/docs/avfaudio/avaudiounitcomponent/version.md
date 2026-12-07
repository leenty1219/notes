---
title: "version"
path: /documentation/avfaudio/avaudiounitcomponent/version
url: https://developer.apple.com/documentation/avfaudio/avaudiounitcomponent/version
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# version

*Instance Property*

The audio unit component version number.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var version: Int { get }
```

## Discussion

The version number is an `NSNumber` made of a hexadecimal number with a major, minor, and dot-release format, such as `0xMMMMmmDD`.

## See Also

### Getting Audio Unit component information

- [`audioComponentDescription`](audiocomponentdescription.md) — The audio component description.
- [`availableArchitectures`](availablearchitectures.md) — An array of architectures that the audio unit supports.
- [`configurationDictionary`](configurationdictionary.md) — The audio unit component’s configuration dictionary.
- [`hasCustomView`](hascustomview.md) — A Boolean value that indicates whether the audio unit component has a custom view.
- [`hasMIDIInput`](hasmidiinput.md) — A Boolean value that indicates whether the audio unit component has MIDI input.
- [`hasMIDIOutput`](hasmidioutput.md) — A Boolean value that indicates whether the audio unit component has MIDI output.
- [`manufacturerName`](manufacturername.md) — The name of the manufacturer of the audio unit component.
- [`name`](name.md) — The name of the audio unit component.
- [`passesAUVal`](passesauval.md) — A Boolean value that indicates whether the audio unit component passes the validation tests.
- [`isSandboxSafe`](issandboxsafe.md) — A Boolean value that indicates whether the audio unit component is safe for sandboxing.
- [`supportsNumberInputChannels(_:outputChannels:)`](supportsnumberinputchannels(__outputchannels_)~c4ed24.md) — Gets a Boolean value that indicates whether the audio unit component supports the specified number of input and output channels.
- [`typeName`](typename.md) — The audio unit component type.
- [`versionString`](versionstring.md) — A string that represents the audio unit component version number.
- [`componentURL`](componenturl.md) — The URL of the audio unit component. *(deprecated)*
