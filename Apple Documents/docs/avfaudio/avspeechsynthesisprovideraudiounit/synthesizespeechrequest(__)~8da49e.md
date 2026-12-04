---
title: "synthesizeSpeechRequest(_:)"
path: /documentation/avfaudio/avspeechsynthesisprovideraudiounit/synthesizespeechrequest(_:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisprovideraudiounit/synthesizespeechrequest(_:)
kind: method
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# synthesizeSpeechRequest(_:)

*Instance Method*

Sets the text to synthesize and the voice to use.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
func synthesizeSpeechRequest(_ speechRequest: AVSpeechSynthesisProviderRequest)
```

## Parameters

- `speechRequest`: A speech request to synthesize.

## Discussion

When the synthesizer finishes generating audio buffers for the speech request, use [`AUInternalRenderBlock`](../../audiotoolbox/auinternalrenderblock.md) to report [`offlineUnitRenderAction_Complete`](../../audiotoolbox/audiounitrenderactionflags/offlineunitrenderaction_complete.md).

## See Also

### Rendering speech

- [`AVSpeechSynthesisProviderRequest`](../avspeechsynthesisproviderrequest.md) — An object that represents the text to synthesize and the voice to use.
