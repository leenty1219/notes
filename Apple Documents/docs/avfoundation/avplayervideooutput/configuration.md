---
title: "AVPlayerVideoOutput.Configuration"
path: /documentation/avfoundation/avplayervideooutput/configuration
url: https://developer.apple.com/documentation/avfoundation/avplayervideooutput/configuration
kind: class
module: AVFoundation
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS 1.1+, watchOS 10.2+"
---

# AVPlayerVideoOutput.Configuration

*Class*

An object that provides configuration information for the related player item.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS 1.1+, watchOS 10.2+

```swift
class Configuration
```

## Topics

### Inspecting the configuration

- [`sourcePlayerItem`](configuration/sourceplayeritem.md) — The player item that’s the source of this configuration.
- [`dataChannelDescription`](configuration/datachanneldescription.md) — An array of data channels selected for this configuration.
- [`activationTime`](configuration/activationtime.md) — The host time this configuration became active on its associated player object.
- [`preferredTransform`](configuration/preferredtransform.md) — The preferred transform of the visual media.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing video data

- [`sample(forHostTime:)`](sample(forhosttime_)~06a81f.md) — Retrieves a video sample along with auxiliary information for display at the specified host time.
- [`AVPlayerVideoOutput.Sample`](sample.md) — A video frame along with auxiliary information for display at the specified presentation time.
- [`taggedBuffers(forHostTime:)`](taggedbuffers(forhosttime_)~f3e90c.md) *(deprecated)*
