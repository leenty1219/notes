---
title: "AVAudioEnvironmentNode"
path: /documentation/avfaudio/avaudioenvironmentnode
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentnode
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioEnvironmentNode

*Class*

An object that simulates a 3D audio environment.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAudioEnvironmentNode
```

## Overview

The `AVAudioEnvironmentNode` class is a mixer node that simulates a 3D audio environment. Any node that conforms to [`AVAudioMixing`](avaudiomixing.md) can act as a source node, such as [`AVAudioPlayerNode`](avaudioplayernode.md).

The environment node has an implicit listener. You set the listener’s position and orientation, and the system then controls the way the user experiences the virtual world.

To help characterize the environment, this class defines properties for distance attenuation and reverberation.

[`AVAudio3DMixingSourceMode`](avaudio3dmixingsourcemode.md) affects how inputs with different channel configurations render. Spatialization applies only to inputs with a mono channel connection format. This class doesn’t spatialize stereo inputs or support inputs with connection formats of more than two channels.

To set the node’s output to a multichannel format, use an [`AVAudioFormat`](avaudioformat.md) that has one of the following [Audio Channel Layout Tags](../coreaudiotypes/audio-channel-layout-tags.md):

- [`kAudioChannelLayoutTag_AudioUnit_4`](../coreaudiotypes/kaudiochannellayouttag_audiounit_4.md)
- [`kAudioChannelLayoutTag_AudioUnit_5_0`](../coreaudiotypes/kaudiochannellayouttag_audiounit_5_0.md)
- [`kAudioChannelLayoutTag_AudioUnit_6_0`](../coreaudiotypes/kaudiochannellayouttag_audiounit_6_0.md)
- [`kAudioChannelLayoutTag_AudioUnit_7_0`](../coreaudiotypes/kaudiochannellayouttag_audiounit_7_0.md)
- [`kAudioChannelLayoutTag_AudioUnit_7_0_Front`](../coreaudiotypes/kaudiochannellayouttag_audiounit_7_0_front.md)
- [`kAudioChannelLayoutTag_AudioUnit_8`](../coreaudiotypes/kaudiochannellayouttag_audiounit_8.md)

## Topics

### Creating an environment node

- [`init()`](avaudioenvironmentnode/init().md) — Creates a new environment node object.

### Positioning the listener

- [`listenerPosition`](avaudioenvironmentnode/listenerposition.md) — The listener’s position in the 3D environment.
- [`listenerAngularOrientation`](avaudioenvironmentnode/listenerangularorientation.md) — The listener’s angular orientation in the environment.
- [`listenerVectorOrientation`](avaudioenvironmentnode/listenervectororientation.md) — The listener’s vector orientation in the environment.
- [`isListenerHeadTrackingEnabled`](avaudioenvironmentnode/islistenerheadtrackingenabled.md) — A Boolean value that indicates whether the listener orientation is automatically rotated based on head orientation.

### Configuring attenuation and reverb

- [`distanceAttenuationParameters`](avaudioenvironmentnode/distanceattenuationparameters.md) — The distance attenuation parameters for the environment.
- [`reverbParameters`](avaudioenvironmentnode/reverbparameters.md) — The reverb parameters for the environment.

### Configuring the output

- [`outputVolume`](avaudioenvironmentnode/outputvolume.md) — The mixer’s output volume.
- [`outputType`](avaudioenvironmentnode/outputtype.md) — The type of output hardware.
- [`AVAudioEnvironmentOutputType`](avaudioenvironmentoutputtype.md) — The output types for using with the automatic 3D mixing rendering algorithm.

### Inspecting rendering algorithms

- [`applicableRenderingAlgorithms`](avaudioenvironmentnode/applicablerenderingalgorithms.md) — An array of rendering algorithms applicable to the environment node.

### Getting the input bus

- [`nextAvailableInputBus`](avaudioenvironmentnode/nextavailableinputbus.md) — An unused input bus.

## Relationships

### Inherits From

- [`AVAudioNode`](avaudionode.md) — An object you use for audio generation, processing, or an I/O block.

### Conforms To

- [`AVAudio3DMixing`](avaudio3dmixing.md) — A collection of properties that define 3D mixing properties.
- [`AVAudioMixing`](avaudiomixing.md) — A collection of properties that are applicable to the input bus of a mixer node.
- [`AVAudioStereoMixing`](avaudiostereomixing.md) — A protocol that defines stereo mixing properties a mixer uses.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Spatial audio

- [`AVAudioEnvironmentDistanceAttenuationParameters`](avaudioenvironmentdistanceattenuationparameters.md) — An object that specifies the amount of attenuation distance, the gradual loss in audio intensity, and other characteristics.
- [`AVAudioEnvironmentReverbParameters`](avaudioenvironmentreverbparameters.md) — A class that encapsulates the parameters that you use to control the reverb of the environment node class.
- [`AVAudio3DMixing`](avaudio3dmixing.md) — A collection of properties that define 3D mixing properties.
