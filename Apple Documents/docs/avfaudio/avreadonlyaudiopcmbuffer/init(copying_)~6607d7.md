---
title: "init(copying:)"
path: /documentation/avfaudio/avreadonlyaudiopcmbuffer/init(copying:)
url: https://developer.apple.com/documentation/avfaudio/avreadonlyaudiopcmbuffer/init(copying:)
kind: init
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(copying:)

*Initializer*

Creates a read-only buffer by copying audio data from an existing PCM buffer.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
init(copying buffer: AVAudioPCMBuffer)
```

## Parameters

- `buffer`: The source PCM buffer to copy from.

## Discussion

This initializer creates a new `AVAudioPCMBuffer` and copies all audio data, ensuring the original buffer can continue to be used safely.

## See Also

### Creating a read-only buffer

- [`init(format:frameCapacity:initializingWith:)`](init(format_framecapacity_initializingwith_)~3ebb63.md) — Creates a read-only buffer by allocating and initializing audio data via closure.
- [`init(unsafeRetaining:)`](init(unsaferetaining_)~9cd1da.md) — Creates a read-only buffer by retaining the existing PCM buffer without copying.
