---
title: "audioComponentDescription"
path: /documentation/avfaudio/avaudiounitcomponent/audiocomponentdescription
url: https://developer.apple.com/documentation/avfaudio/avaudiounitcomponent/audiocomponentdescription
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# audioComponentDescription

*Instance Property*

The audio component description.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var audioComponentDescription: AudioComponentDescription { get }
```

## See Also

### Getting Audio Unit component information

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
- [`version`](version.md) — The audio unit component version number.
- [`versionString`](versionstring.md) — A string that represents the audio unit component version number.
- [`componentURL`](componenturl.md) — The URL of the audio unit component. *(deprecated)*
