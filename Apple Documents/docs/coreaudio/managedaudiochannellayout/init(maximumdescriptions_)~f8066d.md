---
title: "init(maximumDescriptions:)"
path: /documentation/coreaudio/managedaudiochannellayout/init(maximumdescriptions:)
url: https://developer.apple.com/documentation/coreaudio/managedaudiochannellayout/init(maximumdescriptions:)
kind: init
module: Core Audio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+"
---

# init(maximumDescriptions:)

*Initializer*

Creates a new `ManagedAudioChannelLayout` that can hold up to `maximumDescriptions`.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+

```swift
init(maximumDescriptions: Int)
```

## Parameters

- `maximumDescriptions`: The maximum number of `AudioChannelDescription` this `ManagedAudioChannelLayout` can hold. This must be greater than `0`.

## Discussion

Use `ManagedAudioChannelLayout(tag:)` if no `AudioChannelDescription` are needed.
