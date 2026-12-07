---
title: "AVAssetPlaybackAssistant"
path: /documentation/avfoundation/avassetplaybackassistant
url: https://developer.apple.com/documentation/avfoundation/avassetplaybackassistant
kind: class
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AVAssetPlaybackAssistant

*Class*

An object that provides playback information for an asset.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
class AVAssetPlaybackAssistant
```

## Topics

### Creating a playback assistant

- [`init(asset:)`](avassetplaybackassistant/init(asset_)~31277b.md) — Creates a playback assistant to inspect the specified asset.

### Loading playback configuration options

- [`loadPlaybackConfigurationOptions(completionHandler:)`](avassetplaybackassistant/loadplaybackconfigurationoptions(completionhandler_)~3a5425.md) — Loads playback configuration options for an asset.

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Utilities

- [`AVAssetPlaybackConfigurationOption`](avassetplaybackconfigurationoption.md) — A structure that defines playback configuration options for an asset.
