---
title: "instantiate(with:options:completionHandler:)"
path: /documentation/avfaudio/avaudiounit/instantiate(with:options:completionhandler:)
url: https://developer.apple.com/documentation/avfaudio/avaudiounit/instantiate(with:options:completionhandler:)
kind: method
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# instantiate(with:options:completionHandler:)

*Type Method*

Creates an instance of an audio unit component asynchronously and wraps it in an audio unit class.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
class func instantiate(with audioComponentDescription: AudioComponentDescription, options: AudioComponentInstantiationOptions = [], completionHandler: @escaping @Sendable (AVAudioUnit?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
class func instantiate(with audioComponentDescription: AudioComponentDescription, options: AudioComponentInstantiationOptions = []) async throws -> AVAudioUnit
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `audioComponentDescription`: The component to create.
- `options`: The options the method uses to create the component.
- `completionHandler`: A handler the framework calls in an arbitrary thread context when creation completes. Retain the [`AVAudioUnit`](../avaudiounit.md) this handler provides.

## Discussion

You must create components with flags that include [`requiresAsyncInstantiation`](../../audiotoolbox/audiocomponentflags/requiresasyncinstantiation.md) asynchronously through this method if they’re for use with [`AVAudioEngine`](../avaudioengine.md).

The [`AVAudioUnit`](../avaudiounit.md) instance is usually a subclass that the method selects according to the components type. For example, [`AVAudioUnitEffect`](../avaudiouniteffect.md), [`AVAudioUnitGenerator`](../avaudiounitgenerator.md), [`AVAudioUnitMIDIInstrument`](../avaudiounitmidiinstrument.md), or [`AVAudioUnitTimeEffect`](../avaudiounittimeeffect.md).
