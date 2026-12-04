---
title: "supportsNumberInputChannels(_:outputChannels:)"
path: /documentation/avfaudio/avaudiounitcomponent/supportsnumberinputchannels(_:outputchannels:)
url: https://developer.apple.com/documentation/avfaudio/avaudiounitcomponent/supportsnumberinputchannels(_:outputchannels:)
kind: method
module: AVFAudio
platforms: "macOS 10.10+"
---

# supportsNumberInputChannels(_:outputChannels:)

*Instance Method*

Gets a Boolean value that indicates whether the audio unit component supports the specified number of input and output channels.

**Availability:** macOS 10.10+

```swift
func supportsNumberInputChannels(_ numInputChannels: Int, outputChannels numOutputChannels: Int) -> Bool
```

## Parameters

- `numInputChannels`: The number of input channels.
- `numOutputChannels`: The number of output channels.

## Return Value

A value of [`true`](../../swift/true.md) if the audio unit component supports the specified number of input and output channels; otherwise, [`false`](../../swift/false.md).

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
- [`typeName`](typename.md) — The audio unit component type.
- [`version`](version.md) — The audio unit component version number.
- [`versionString`](versionstring.md) — A string that represents the audio unit component version number.
- [`componentURL`](componenturl.md) — The URL of the audio unit component. *(deprecated)*
