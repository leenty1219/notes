---
title: "AVCaptureAudioChannel"
path: /documentation/avfoundation/avcaptureaudiochannel
url: https://developer.apple.com/documentation/avfoundation/avcaptureaudiochannel
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# AVCaptureAudioChannel

*Class*

An object that monitors average and peak power levels for an audio channel in a capture connection.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
class AVCaptureAudioChannel
```

## Overview

You don’t create instances of this class directly. Instead, an [`AVCaptureConnection`](avcaptureconnection.md) object that connects an audio input to an audio output provides an array of [`AVCaptureAudioChannel`](avcaptureaudiochannel.md) objects, one for each channel of audio available. You can poll for audio levels by iterating through these audio channel objects.

## Topics

### Configuring a channel

- [`isEnabled`](avcaptureaudiochannel/isenabled.md) — A Boolean value that indicates whether the channel is in an enabled state.
- [`volume`](avcaptureaudiochannel/volume.md) — The current volume (gain) of the channel.

### Accessing power levels

- [`averagePowerLevel`](avcaptureaudiochannel/averagepowerlevel.md) — The instantaneous average power level in decibels.
- [`peakHoldLevel`](avcaptureaudiochannel/peakholdlevel.md) — The peak hold power level in decibels.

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

### Connecting inputs and outputs

- [`connections`](avcapturesession/connections.md) — The connections between inputs and outputs that a capture session contains.
- [`addConnection(_:)`](avcapturesession/addconnection(__)~583365.md) — Adds a connection to the capture session.
- [`canAddConnection(_:)`](avcapturesession/canaddconnection(__)~ad46da.md) — Determines whether a you can add a connection to a capture session.
- [`addInputWithNoConnections(_:)`](avcapturesession/addinputwithnoconnections(__)~6f0ea1.md) — Adds a capture input to a session without forming any connections.
- [`addOutputWithNoConnections(_:)`](avcapturesession/addoutputwithnoconnections(__)~c87c26.md) — Adds a capture output to the session without forming any connections.
- [`removeConnection(_:)`](avcapturesession/removeconnection(__)~595a56.md) — Removes a capture connection from the session.
