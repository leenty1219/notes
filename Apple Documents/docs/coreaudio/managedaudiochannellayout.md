---
title: "ManagedAudioChannelLayout"
path: /documentation/coreaudio/managedaudiochannellayout
url: https://developer.apple.com/documentation/coreaudio/managedaudiochannellayout
kind: struct
module: Core Audio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+"
---

# ManagedAudioChannelLayout

*Structure*

This structure is used to specify channel layouts in files and hardware.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+

```swift
struct ManagedAudioChannelLayout
```

## Topics

### Structures

- [`ManagedAudioChannelLayout.ChannelDescriptions`](managedaudiochannellayout/channeldescriptions-swift.struct.md) — A collection of `AudioChannelDescription`s.

### Initializers

- [`init(audioChannelLayoutPointer:deallocator:)`](managedaudiochannellayout/init(audiochannellayoutpointer_deallocator_)~10a59c.md) — Creates a new `ManagedAudioChannelLayout` from an existing pointer to an `AudioChannelLayout`.
- [`init(channelDescriptions:)`](managedaudiochannellayout/init(channeldescriptions_)~c5422b.md) — Creates a new `ManagedAudioChannelLayout` from an array of `AudioChannelDescription`.
- [`init(maximumDescriptions:)`](managedaudiochannellayout/init(maximumdescriptions_)~f8066d.md) — Creates a new `ManagedAudioChannelLayout` that can hold up to `maximumDescriptions`.
- [`init(tag:)`](managedaudiochannellayout/init(tag_)~e54726.md) — Creates a new `ManagedAudioChannelLayout` with a given tag.

### Instance Properties

- [`bitmap`](managedaudiochannellayout/bitmap.md) — If `tag` is set to `kAudioChannelLayoutTag_UseChannelBitmap`, this is the channel usage bitmap.
- [`channelDescriptions`](managedaudiochannellayout/channeldescriptions-swift.property.md) — The `AudioChannelDescription`s that describe the layout.
- [`numberOfChannels`](managedaudiochannellayout/numberofchannels.md) — The number of channels described by this `ManagedAudioChannelLayout`.
- [`sizeInBytes`](managedaudiochannellayout/sizeinbytes.md) — The size, in bytes, of the backing `AudioChannelLayout`.
- [`tag`](managedaudiochannellayout/tag.md) — The `AudioChannelLayoutTag` that indicates the layout.

### Instance Methods

- [`setAllToUnknown()`](managedaudiochannellayout/setalltounknown().md) — Sets all `AudioChannelDescriptions` to `kAudioChannelLabel_Unknown`.
- [`withUnsafeMutablePointer(_:)`](managedaudiochannellayout/withunsafemutablepointer(__)~acd7eb.md) — Calls a closure with a mutable pointer to the backing `AudioChannelLayout`.
- [`withUnsafePointer(_:)`](managedaudiochannellayout/withunsafepointer(__)~29ce5a.md) — Calls a closure with a pointer to the backing `AudioChannelLayout`.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
