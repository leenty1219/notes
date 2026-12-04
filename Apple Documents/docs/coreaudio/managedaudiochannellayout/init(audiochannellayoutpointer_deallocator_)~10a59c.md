---
title: "init(audioChannelLayoutPointer:deallocator:)"
path: /documentation/coreaudio/managedaudiochannellayout/init(audiochannellayoutpointer:deallocator:)
url: https://developer.apple.com/documentation/coreaudio/managedaudiochannellayout/init(audiochannellayoutpointer:deallocator:)
kind: init
module: Core Audio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+"
---

# init(audioChannelLayoutPointer:deallocator:)

*Initializer*

Creates a new `ManagedAudioChannelLayout` from an existing pointer to an `AudioChannelLayout`.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+

```swift
init(audioChannelLayoutPointer: AudioChannelLayout.UnsafePointer, deallocator: @escaping (AudioChannelLayout.UnsafePointer) -> Void)
```

## Parameters

- `audioChannelLayoutPointer`: A pointer to an existing `AudioChanneLayout`.
- `deallocator`: A closure that will be called when `audioChannelLayoutPointer` is no longer used.

## Discussion

Any mutation on the new `ManagedAudioChannelLayout` will perform a copy of the `audioChannelLayoutPointer` values.
