---
title: "audio(_:)"
path: /documentation/appintents/appentitycontext/audio(_:)
url: https://developer.apple.com/documentation/appintents/appentitycontext/audio(_:)
kind: method
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# audio(_:)

*Type Method*

An audio-related context.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
static func audio(_ audioContext: AudioContext) -> AppEntityContext
```

## Parameters

- `audioContext`: The specific [`AudioContext`](../audiocontext.md) describing the audio activity for this donation.
